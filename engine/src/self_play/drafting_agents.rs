//! Drafting-Entscheidung und die Agenten der Partie-Schleife (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Ergebnis eines Drafting-Entscheids eines [`DraftingAgent`].
pub(super) struct DraftingDecision {
    pub(super) chosen: Action,
    /// Policy-Target fuer den Trainings-Record -- `Some` NUR bei
    /// aufzeichnenden Zugquellen (Self-Play-Pfade), `None` in Arena-Pfaden
    /// (dort wird nichts aufgezeichnet).
    pub(super) policy: Option<Vec<Value>>,
    /// Wurzel-Q der Netz-Suche (nur `NetSelfPlayAgent`, sonst `None`).
    pub(super) root_q: Option<f64>,
    /// Zweiter Wurzelwert P(Sieg) derselben Suche (`root_win_p`,
    /// `net_mcts::take_last_root_win_p`); `Some` genau dann, wenn `root_q`
    /// aus einer Suche ueber `net_root_child_stats_policy_prior_and_own` kommt.
    pub(super) root_win_p: Option<f64>,
    /// Margin-Momente der Wurzel derselben Suche (`root_margin_mean`,
    /// `root_margin_sq_mean`; `net_mcts::take_last_root_margin`, par.5d).
    /// `Some` nur bei einem Netz mit den Ausgaengen `value_m1`/`value_m2`.
    pub(super) root_margin: Option<(f64, f64)>,
    /// Sims-Beleg dieser Suche (`PREREG_entity_g2_window.md` par.7):
    /// Knotenart (`net_mcts::node_kind_of`), Budget, gelaufene
    /// Wurzel-Simulationen. Nur `NetSelfPlayAgent` mit echter Suche.
    pub(super) search_sims: Option<(crate::net_mcts::NodeKind, u32, u64)>,
    /// completed-Q je Wurzelkandidat (nur `NetSelfPlayAgent`, sonst leer).
    pub(super) root_child_q: Vec<f64>,
    /// Wird als `policy_target_valid` in den Record geschrieben. `None` = Feld
    /// fehlt (Bestandsverhalten, Ziel gilt als gueltig). Zwei Quellen, die sich
    /// nie ueberschneiden: der PCR-Muenzwurf im `NetSelfPlayAgent` (nur
    /// `--mode network`) und der v2-Vorzug im `HeuristicSelfPlayAgent` (nur
    /// `--mode mcts`). Frueher `pcr_is_full` -- der Name log, seit der zweite
    /// Schreiber dazukam.
    pub(super) policy_target_valid: Option<bool>,
    /// Vorzugs-Kandidat der Bauer-Kette, falls einer existierte -- fuer den
    /// Spaltenbau-Trace des Arena-Pfads (`column_build_trace`).
    pub(super) preference: Option<Action>,
    /// #16 (Code-Review 2026-09-26): `true` GENAU DANN, wenn die Suche keine
    /// brauchbare Besuchsverteilung lieferte und der Zug eine rein zufaellige
    /// legale Aktion ist (Rueckfall in [`drafting_policy`] bzw.
    /// [`net_drafting_policy_with_fallback_flag`]). Das Policy-Ziel ist dann
    /// eine Eins auf diesem Zufallszug. Wird als Record-Feld
    /// `fallback_random_action: true` geschrieben -- NUR in diesem Fall, sonst
    /// fehlt das Feld (byte-identisch zum Bestand).
    pub(super) fallback_random_action: bool,
    /// PREREG_targeted_branching.md par.7: Policy-Diskrepanz
    /// `KL(completed-Q-Ziel || Prior)` an der Wurzel der Suche dieses
    /// Entscheids. `Some` NUR bei `MOSAIC_EXCURSION_KL_WEIGHT=1` UND echter
    /// Netzsuche (`NetSelfPlayAgent`, mehr als eine legale Aktion, kein
    /// Vorzug, kein Rueckfall); sonst `None`. Wird NICHT in den Record
    /// geschrieben -- nur das Abzweig-Gewicht liest es (und der Abzweig-Record
    /// des Ausflugs traegt es als `branch_kl`).
    pub(super) policy_kl: Option<f64>,
}

impl DraftingDecision {
    /// Arena-Entscheid ohne Aufzeichnungs-Nebenprodukte.
    pub(super) fn plain(chosen: Action) -> Self {
        DraftingDecision {
            chosen,
            policy: None,
            root_q: None,
            root_win_p: None,
            root_margin: None,
            search_sims: None,
            root_child_q: Vec::new(),
            policy_target_valid: None,
            preference: None,
            fallback_random_action: false,
            policy_kl: None,
        }
    }
}

/// #16: Record-Feld des Such-Rueckfalls. `Some(true)` nur bei ausgeloestem
/// Rueckfall, sonst `None` = kein Feld (Muster
/// `return_order_randomized_field`).
pub(super) fn fallback_random_action_field(fired: bool) -> Option<Value> {
    fired.then(|| json!(true))
}

/// Zugquelle EINES Spielers fuer die Drafting-Phase der vereinheitlichten
/// Schleife (Prereg §2: Heuristik-MCTS / Netz-Suche / Netz-Suche+Vorzug als
/// Trait-Objekt). Die Schleife reicht den bereits abgeleiteten Such-RNG
/// (`derive_search_seed`, PREREG_search_rng_split.md) und den 1-basierten
/// Halbzug-Zaehler (`move_number`, nur fuer τ-Annealing relevant) herein.
pub(super) trait DraftingAgent {
    fn decide(
        &self,
        state: &GameState,
        actions: &[Action],
        search_rng: &mut StdRng,
        move_number: u64,
    ) -> DraftingDecision;
}

/// Heuristik-MCTS mit aktionsabhaengiger Temperatur + Policy-Aufzeichnung
/// (Port self_play.py:172) -- die Zugquelle von `play_one_game`.
pub(super) struct HeuristicSelfPlayAgent {
    pub(super) base_sims: u32,
    pub(super) c: f64,
    /// Heuristik-Variante fuer die DRAFTING-Entscheidung -- dieselbe Rolle wie
    /// in `HeuristicArenaAgent`. Bis 2026-08-25 fehlte dieses Feld beim
    /// Vorgaenger hv2, und der Lehrer kam im Self-Play deshalb gar nicht an:
    /// die Variante erreichte nur den Tiling-Schritt, ein `v2huelle`-Korpus war
    /// bitgleich mit `v1`.
    pub(super) variant: crate::mcts::HeuristicVariant,
}

impl DraftingAgent for HeuristicSelfPlayAgent {
    fn decide(
        &self,
        state: &GameState,
        actions: &[Action],
        search_rng: &mut StdRng,
        _move_number: u64,
    ) -> DraftingDecision {
        // hv3-Vorzug ZUERST: Praeferenz statt Verbot, greift nur bei einem
        // LEGALEN Zug, sonst entscheidet die Suche frei. Ein Beschneiden der
        // Aktionsmenge war gemessen spielzerstoerend (PREREG_provocation.md
        // par.7/par.9, Endstand 6-15 statt 47,80).
        //
        // Der Vorzug bleibt ein Override und wandert NICHT als Prior in die
        // Suche -- das waere ein Agent, den niemand gemessen hat, und die
        // Suche koennte genau die Spaltenvollendungen wieder wegoptimieren,
        // fuer die der Korpus da ist.
        let preferred = if self.variant.is_hv3() {
            crate::plate_builder_v3::drafting_preference(state).filter(|a| actions.contains(a))
        } else {
            None
        };
        if let Some(a) = preferred {
            // Das Policy-Ziel waere hier eine reine Eins auf dem erzwungenen
            // Zug -- ein Ziel, das nicht aus der Suche stammt. Der Record
            // traegt es, wird aber als policy-ungueltig markiert; die
            // Value-Labels bleiben gueltig (dieselbe Bauform wie beim
            // PCR-Muenzwurf des Netz-Agenten).
            let entry = json!({ "action": action_to_env_dict(state, &a), "prob": 1.0 });
            return DraftingDecision {
                policy: Some(vec![entry]),
                policy_target_valid: Some(false),
                preference: Some(a.clone()),
                ..DraftingDecision::plain(a)
            };
        }
        let n = actions.len();
        // Aktionsabhängige Temperatur (Port self_play.py:172) -- seit
        // PREREG_v25_window.md par.14 in `action_temp_for` zentralisiert,
        // damit Heuristik- und Netz-Pfad (Knopf `MOSAIC_ACTION_TEMP`)
        // nachweislich dieselbe Staffel fahren. Werte unveraendert:
        // n > 50 -> 0,7; n > 15 -> 0,4; sonst 0,15.
        let temp = action_temp_for(n);
        let (chosen, policy, fallback) = if n == 1 {
            let a = actions[0].clone();
            let entry = json!({ "action": action_to_env_dict(state, &a), "prob": 1.0 });
            (a, vec![entry], false)
        } else {
            drafting_policy(state, actions, self.base_sims, self.c, temp, search_rng, self.variant)
        };
        DraftingDecision {
            policy: Some(policy),
            // #16: beim Rueckfall ist das Ziel eine Eins auf dem Zufallszug --
            // als policy-ungueltig markieren (Muster Startkuppel-Streuung:
            // `policy_target_valid=false` PLUS eigene Flagge, weil die Kette
            // mit `MOSAIC_IGNORE_POLICY_TARGET_VALID=1` faehrt). Ohne Rueckfall
            // `None` wie bisher.
            policy_target_valid: fallback.then_some(false),
            fallback_random_action: fallback,
            ..DraftingDecision::plain(chosen)
        }
    }
}

/// Heuristik-MCTS-Arena-Gegner (argmax, keine Aufzeichnung, KEIN Vorzug --
/// die Heuristik-Seite von `play_net_game` kennt die Bauer-Knoepfe nicht).
pub(super) struct HeuristicArenaAgent {
    pub(super) base_sims: u32,
    pub(super) c: f64,
    /// Heuristik-Variante fuer die DRAFTING-Entscheidung. `Hv1` an jeder
    /// Bestandsstelle (die Konstruktoren setzen es dort explizit).
    pub(super) variant: crate::mcts::HeuristicVariant,
}

/// Die Drafting-Entscheidung der Heuristik-Arena-Seite -- als FREIE Funktion,
/// damit der Worker-Pfad sie aufrufen kann, ohne sie nachzubauen.
///
/// Gegenstueck zu [`net_arena_choose_action`] und aus demselben Grund
/// herausgeloest: `net_arena_choice_state_json` ruft ausdruecklich "GENAU die
/// Funktion, die auch `NetArenaAgent::decide` verwendet, keine zweite
/// Auswahl-Logik". Fuer die Heuristik gab es diese Funktion bis 2026-08-26
/// nicht -- die Logik lag im `decide`-Rumpf und war damit nur ueber den
/// Agenten erreichbar. Ein eingefrorenes Heuristik-Artefakt braucht sie aber
/// von aussen (Nutzer-Auftrag: gefrorene Agenten spielen gegeneinander).
///
/// Reine Extraktion, kein Verhaltenswechsel: derselbe Rumpf, derselbe
/// `dynamic_sims`-Aufruf, dieselbe Reihenfolge (v2-Vorzug ZUERST, dann Suche).
pub(crate) fn heuristic_arena_choose_action(
    state: &GameState,
    actions: &[Action],
    search_rng: &mut StdRng,
    base_sims: u32,
    c: f64,
    variant: crate::mcts::HeuristicVariant,
) -> Action {
    if actions.len() == 1 {
        return actions[0].clone();
    }
    let s = dynamic_sims(base_sims, actions.len());
    // hv3-Vorzug ZUERST -- Praeferenz statt Verbot, greift nur bei einem
    // LEGALEN Zug, sonst entscheidet die Suche frei. Bei `Hv1` ist der
    // `unwrap_or_else`-Zweig der EINZIGE gelaufene Code: bitidentischer
    // Bestand, kein zusaetzlicher Aufruf, keine Zufallszahl.
    let preferred = if variant.is_hv3() {
        crate::plate_builder_v3::drafting_preference(state).filter(|a| actions.contains(a))
    } else {
        None
    };
    preferred.unwrap_or_else(|| {
        crate::mcts::search_drafting_action_with_variant(state, s, c, search_rng, variant)
            .unwrap_or_else(|| actions[0].clone())
    })
}

impl DraftingAgent for HeuristicArenaAgent {
    fn decide(
        &self,
        state: &GameState,
        actions: &[Action],
        search_rng: &mut StdRng,
        _move_number: u64,
    ) -> DraftingDecision {
        DraftingDecision::plain(heuristic_arena_choose_action(
            state, actions, search_rng, self.base_sims, self.c, self.variant,
        ))
    }
}

/// Netz-Gumbel-Suche fuer Arena-Partien (argmax, keine Aufzeichnung).
/// `preference` ist die EXPLIZITE Seitigkeits-Konfiguration des Bauer-Vorzugs
/// (Prereg §3.4): `play_net_game` setzt ihn NUR auf der Netz-Seite
/// (einseitig -- die Heuristik-Gegenseite ist ohnehin ein anderer Agent),
/// `play_net_vs_net_game` auf BEIDEN Seiten (beidseitig). Kein Pfad-Zufall
/// mehr, sondern Konstruktor-Argument.
pub(super) struct NetArenaAgent<'n> {
    pub(super) net: &'n Net,
    pub(super) base_sims: u32,
    pub(super) c_puct: f64,
    pub(super) preference: bool,
    /// PREREG_agent_encapsulation.md par.3/par.4 (Welle 1, Pilot): pro-Seite
    /// Suchkonfiguration (Welle 1: nur `implicit_minimax_alpha`). Aufloesung
    /// Spec-Datei -> `SearchConfig` bzw. `None` -> `SearchConfig::from_env()`
    /// passiert BEIM AUFRUFER (`play_net_game`/`play_net_vs_net_game`), hier
    /// liegt nur noch der fertige Wert.
    pub(super) search_config: crate::net_mcts::SearchConfig,
    /// `PREREG_tree_reuse.md` par.2 (ENTWURF): der Suchbaum des letzten
    /// eigenen Entscheids, gehalten fuer die naechste Suche dieser Seite. Lebt
    /// so lange wie der Agent, also eine Partie. Bei `search_config.tree_reuse
    /// == false` bleibt er `None` und wird nie beruehrt (Bestand).
    pub(super) retained_tree: std::cell::RefCell<Option<crate::net_mcts::RetainedTree>>,
}

impl DraftingAgent for NetArenaAgent<'_> {
    fn decide(
        &self,
        state: &GameState,
        actions: &[Action],
        search_rng: &mut StdRng,
        _move_number: u64,
    ) -> DraftingDecision {
        let preference_candidate = if actions.len() == 1 {
            None
        } else if self.preference {
            builder_drafting_preference(state)
        } else {
            None
        };
        let chosen = if self.search_config.tree_reuse {
            // PREREG_tree_reuse.md par.2: derselbe Auswahlweg, nur mit dem
            // gehaltenen Baum dieser Seite.
            let mut retained = self.retained_tree.borrow_mut();
            net_arena_choose_action_with_tree(
                self.net,
                state,
                actions,
                search_rng,
                self.base_sims,
                self.c_puct,
                self.preference,
                &self.search_config,
                Some(&mut *retained),
            )
        } else {
            net_arena_choose_action(
                self.net, state, actions, search_rng, self.base_sims, self.c_puct, self.preference, &self.search_config,
            )
        };
        DraftingDecision { preference: preference_candidate, ..DraftingDecision::plain(chosen) }
    }
}

/// PREREG_agent_encapsulation.md par.8 (Welle 3): DIE Auswahl-Logik hinter
/// `NetArenaAgent::decide`, als eigenstaendige Funktion -- damit sie sowohl
/// von der Live-Schleife (`unified_game_loop`) als auch von
/// `RefereeGame::drafting_decide_and_apply_inprocess` (`referee.rs`) mit
/// GARANTIERT identischem Verhalten aufgerufen wird (keine zweite Kopie der
/// Bauer-Vorzug/Ein-Aktion-Kurzschluss/Sims-Skalierungs-Logik). Reiner
/// Auszug, KEIN Verhaltensunterschied zum bisherigen `decide`-Koerper.
pub(crate) fn net_arena_choose_action(
    net: &Net,
    state: &GameState,
    actions: &[Action],
    search_rng: &mut StdRng,
    base_sims: u32,
    c_puct: f64,
    preference: bool,
    search_config: &SearchConfig,
) -> Action {
    net_arena_choose_action_with_tree(
        net, state, actions, search_rng, base_sims, c_puct, preference, search_config, None,
    )
}

/// Rumpf von [`net_arena_choose_action`] mit optionalem gehaltenem Suchbaum
/// (`PREREG_tree_reuse.md` par.2, ENTWURF). `retained == None` ist der Bestand
/// Zeile fuer Zeile (`net_search_drafting_action`); `Some` nimmt den Reuse-
/// Einstieg `net_mcts::net_search_drafting_action_reuse`, der den Baum
/// verbraucht und ersetzt. Ein-Aktion-Kurzschluss und Bauer-Vorzug suchen nicht
/// und lassen den Baum stehen; der naechste Entscheid sucht seinen Treffer ueber
/// den Zustand (`net_mcts::take_reuse_start`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn net_arena_choose_action_with_tree(
    net: &Net,
    state: &GameState,
    actions: &[Action],
    search_rng: &mut StdRng,
    base_sims: u32,
    c_puct: f64,
    preference: bool,
    search_config: &SearchConfig,
    retained: Option<&mut Option<crate::net_mcts::RetainedTree>>,
) -> Action {
    if actions.len() == 1 {
        return actions[0].clone();
    }
    let preference_candidate = if preference { builder_drafting_preference(state) } else { None };
    // par.5b (`PREREG_r5_net_vs_solver.md`): eigene Runde-5-Sims dieser Seite,
    // par.4d (`PREREG_entity_search_generations.md`): eigene Sims je Runde 1-4;
    // bei ungesetzten Feldern exakt `base_sims` (Bestand).
    let base = crate::net_mcts::round_adjusted_base_sims(state, base_sims, search_config);
    let s = net_effective_sims(base, actions.len());
    preference_candidate
        .or_else(|| {
            // par.4d Arm R2: Beleg je Knotenart (Budget `s`, gelaufene
            // Simulationen als Differenz des thread-lokalen Zaehlers). Reine
            // Zaehlung; ausgegeben nur, wenn eine Seite `node_kind_net_sims` setzt.
            let before = crate::net_mcts::search_simulations_executed();
            let chosen = match retained {
                None => net_search_drafting_action(net, state, s, c_puct, false, search_rng, search_config),
                Some(tree) => crate::net_mcts::net_search_drafting_action_reuse(
                    net, state, s, c_puct, search_rng, search_config, tree,
                ),
            };
            let executed = crate::net_mcts::search_simulations_executed() - before;
            crate::net_mcts::note_node_sims(state, actions, search_config, s, executed);
            chosen
        })
        .unwrap_or_else(|| actions[0].clone())
}

/// Netz-Suche des Produktions-Self-Plays: Policy-Targets (Gumbel completed-Q),
/// Root-Q-/root_child_q-Logging, PCR-Muenzwurf, τ-Annealing UND Bauer-Vorzug.
/// `preference` explizit wie bei [`NetArenaAgent`] -- `play_net_self_play_game`
/// setzt ihn beidseitig (beide Seiten SIND das Netz, PREREG_ownership_corpus.md
/// §3.1). Der Vorzugs-Kandidat wird BEWUSST VOR dem Ein-Aktion-Kurzschluss
/// berechnet (Bestandsreihenfolge seit 5992f38 -- die Bauer-Module fuehren
/// thread-lokalen Entscheidungs-Zustand, die Aufruf-Reihenfolge bleibt
/// deshalb exakt erhalten). Bei Uebersteuerung ist das Policy-Ziel ein
/// DEMONSTRATIONS-Target: ein-hot auf die uebersteuernde Aktion (prob=1.0),
/// exakt dieselbe Konvention wie der Ein-Aktion-Kurzschluss; `root_q`/
/// `root_child_q` bleiben leer (keine echte Suche gelaufen), beide Felder
/// sind als optional dokumentiert.
pub(super) struct NetSelfPlayAgent<'n> {
    pub(super) net: &'n Net,
    pub(super) base_sims: u32,
    pub(super) c_puct: f64,
    pub(super) add_root_noise: bool,
    pub(super) deterministic: bool,
    pub(super) pcr_full_prob: Option<f64>,
    pub(super) pcr_cheap_sims: u32,
    pub(super) preference: bool,
    /// PREREG_agent_encapsulation.md par.3/par.4 (Welle 1, Pilot): siehe
    /// `NetArenaAgent`s gleichnamiges Feld -- Self-Play (item 3 der Prereg-
    /// Spezifikation) nutzt EIN Spec fuer beide Seiten (beide Seiten SIND
    /// dasselbe Netz).
    pub(super) search_config: crate::net_mcts::SearchConfig,
    /// Weg B (`PREREG_start_position_seeding.md` par.9f): Ausflug-eigener
    /// τ-Umschaltpunkt, RELATIV zu diesem Agenten (siehe
    /// [`excursion_tau_argmax_override`]). Beim Ausflug `Some(1)` -- ab
    /// seinem ersten Halbzug argmax. `None` (alle uebrigen Aufrufer) ->
    /// `net_drafting_policy` faellt auf das GLOBALE
    /// `MOSAIC_TAU_ARGMAX_FROM_MOVE` zurueck (Weg A, byte-identisches
    /// Bestandsverhalten).
    pub(super) tau_argmax_override: Option<usize>,
}

impl DraftingAgent for NetSelfPlayAgent<'_> {
    fn decide(
        &self,
        state: &GameState,
        actions: &[Action],
        search_rng: &mut StdRng,
        move_number: u64,
    ) -> DraftingDecision {
        // Task #14 (PCR): pro echtem Entscheid (>1 legale Aktion) EIN
        // Muenzwurf aus `search_rng` -- nur gezogen, wenn PCR aktiv ist
        // (siehe `pcr_decide_full`-Doku; `None` laesst den RNG unberuehrt).
        let pcr_is_full: Option<bool> = pcr_decide_full(self.pcr_full_prob, actions.len(), search_rng);
        // par.5b (`PREREG_r5_net_vs_solver.md`): eigene Runde-5-Sims ersetzen
        // die VOLLEN Sims; ein PCR-Billigzug bleibt billig. Dasselbe fuer die
        // Sims je Runde 1-4 (par.4d, `round_net_sims`). Bei ungesetzten
        // Feldern exakt `self.base_sims` (Bestand). Billigzug: ohne Spec-Feld
        // `pcr_cheap_node_kinds` exakt `self.pcr_cheap_sims` (Bestand), mit
        // Feld das Billig-Budget nur am Hauptentscheid, Teilknoten und Runde 5
        // nach Spec (`PREREG_entity_search_generations.md` par.6b Nachtrag).
        let effective_sims = match pcr_is_full {
            Some(false) => crate::net_mcts::pcr_cheap_base_sims(state, self.pcr_cheap_sims, &self.search_config),
            _ => crate::net_mcts::round_adjusted_base_sims(state, self.base_sims, &self.search_config),
        };
        let preference_candidate = if self.preference { builder_drafting_preference(state) } else { None };
        // Sechster Wert (PREREG_targeted_branching.md par.7): Policy-Diskrepanz,
        // nur aus einer echten Suche und nur bei aktivem Knopf `Some`.
        let mut root_win_p = None;
        let mut root_margin = None;
        let mut search_sims = None;
        let (chosen, policy, root_q, root_child_q, fallback, policy_kl) = if actions.len() == 1 {
            let a = actions[0].clone();
            let e = json!({ "action": action_to_env_dict(state, &a), "prob": 1.0 });
            (a, vec![e], None, Vec::new(), false, None)
        } else if let Some(a) = preference_candidate.clone() {
            let e = json!({ "action": action_to_env_dict(state, &a), "prob": 1.0 });
            (a, vec![e], None, Vec::new(), false, None)
        } else {
            // g2-Record-Felder (`PREREG_entity_g2_window.md` par.7): zweiter
            // Wurzelwert und Sims-Beleg je Knotenart. Reines Auslesen, kein
            // RNG-Zug, kein Einfluss auf Zug oder Ziel.
            let _ = crate::net_mcts::take_last_root_win_p();
            let _ = crate::net_mcts::take_last_root_margin();
            let sims_before = crate::net_mcts::search_simulations_executed();
            // Blatt-Stichprobe (PREREG_entity_value_metric_validation.md par.7f
            // Stufe 2): NUR die Suche des gespielten Zugs ist scharf. Ohne
            // installierten Sampler (Default) sind beide Aufrufe ein Zugriff auf
            // eine leere thread-lokale Zelle, kein RNG, kein Feld.
            crate::net_mcts::leaf_sampler_arm(move_number);
            // Task #80/#81: Kostenprofil-Kategorie (a) -- Gumbel-Suche der
            // tatsaechlich gespielten Zuege; `timed()` ist ohne
            // `clone_profiling`-Feature ein No-Op (siehe profiling.rs).
            let out = crate::profiling::with_category(crate::profiling::Category::Gumbel, || {
                crate::profiling::timed(crate::profiling::note_gumbel_move_ns, || {
                    net_drafting_policy_with_fallback_flag(
                        self.net, state, actions, effective_sims, self.c_puct, search_rng,
                        self.add_root_noise, self.deterministic, move_number,
                        self.tau_argmax_override, &self.search_config,
                    )
                })
            });
            crate::net_mcts::leaf_sampler_disarm();
            root_win_p = crate::net_mcts::take_last_root_win_p();
            root_margin = crate::net_mcts::take_last_root_margin();
            search_sims = Some((
                crate::net_mcts::node_kind_of(actions),
                net_effective_sims(effective_sims, actions.len()),
                crate::net_mcts::search_simulations_executed() - sims_before,
            ));
            out
        };
        DraftingDecision {
            chosen,
            policy: Some(policy),
            root_q,
            root_win_p,
            root_margin,
            search_sims,
            root_child_q,
            // #16: beim Such-Rueckfall ist das Ziel ungueltig, unabhaengig vom
            // PCR-Wurf (Muster Startkuppel-Streuung). Ohne Rueckfall exakt der
            // Bestandswert `pcr_is_full`.
            policy_target_valid: if fallback { Some(false) } else { pcr_is_full },
            preference: preference_candidate,
            fallback_random_action: fallback,
            policy_kl,
        }
    }
}
