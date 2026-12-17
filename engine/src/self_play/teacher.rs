//! Lehrer-Etikettierung (DAgger): Konfiguration, Auftraege, Etiketten und die Lehrer-Partien (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Rumpf von [`start_placement_step_with_random_p`] mit DAgger-Lehrer
/// (`teacher_start`, Seed bereits mit `TEACHER_SEED_DISTINGUISHER` gemischt).
/// Nur wenn der SCHUELER per Suche gesetzt hat (also ein Policy-Ziel entsteht),
/// sucht der Lehrer zusaetzlich auf demselben Zustand; Policy und
/// Kandidatenmaske kommen dann von ihm, `label_source: "teacher"`. Gespielt
/// wird die Setzung des Schuelers. Ohne Lehrer-Treffer bleibt der Record
/// unveraendert (die Schleife stempelt dort `label_source: "student"`).
pub(super) fn start_placement_step_with_teacher<R: Rng + ?Sized>(
    game: &mut Game,
    rng: &mut R,
    random_p: f64,
    start_search: Option<StartSearchParams<'_>>,
    teacher_start: Option<StartSearchParams<'_>>,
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
    // DAgger: Lehrer-Suche nur, wo der Schueler gesucht hat (Policy-Ziel).
    // Mit `MOSAIC_LABEL_DEFERRED=1` nur vorgemerkt (par.10.15): der Record
    // traegt dann zunaechst das Ziel des Schuelers plus Platzhalter, das
    // Lehrer-Ziel setzt `apply_teacher_resolution` nach den Partien ein.
    let deferred_job = match (&search, &teacher_start) {
        (Some(_), Some(_)) => defer_teacher_job(|| TeacherJob::Start { state: game.state.clone(), pi }),
        _ => None,
    };
    let teacher_search = match (&search, teacher_start) {
        (Some(_), Some(tp)) if deferred_job.is_none() => crate::net_mcts::with_search_diagnostics_isolated(|| {
            search_start_placement_isolated(&tp, &game.state, pi)
        }),
        _ => None,
    };
    let label_search = teacher_search.as_ref().or(search.as_ref());
    let (policy_json, valid_json) = match label_search {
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
    if teacher_search.is_some() {
        m.insert("label_source".into(), json!("teacher"));
    }
    if let Some(j) = deferred_job {
        m.insert(TEACHER_JOB_KEY.into(), json!(j));
    }
    Some(m)
}

/// Strom der Lehrer-Suche. Eigener Wert, Pruefung in
/// `teacher_seed_distinguisher_is_unique`.
pub(crate) const TEACHER_SEED_DISTINGUISHER: u64 = 0x7EAC_4E25_5EED_C0DE;

/// `MOSAIC_LABEL_MODEL` (OnceLock): ONNX des Lehrers, leer/ungesetzt = aus.
pub(crate) fn teacher_model_path() -> Option<String> {
    static CELL: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| {
        std::env::var("MOSAIC_LABEL_MODEL").ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    })
    .clone()
}

/// `MOSAIC_LABEL_SPEC` (OnceLock): Such-Spec des Lehrers, leer/ungesetzt =
/// `SearchConfig::from_env()` (dieselbe Regel wie `--spec` ohne Wert).
pub(crate) fn teacher_spec_path() -> Option<String> {
    static CELL: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| {
        std::env::var("MOSAIC_LABEL_SPEC").ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    })
    .clone()
}

/// Parser fuer `MOSAIC_LABEL_SIMS`: leer = `None` (= `--sims`), sonst eine
/// ganze Zahl >= 1; alles andere `Err`.
pub(crate) fn parse_label_sims(raw: &str) -> Result<Option<u32>, String> {
    let t = raw.trim();
    if t.is_empty() {
        return Ok(None);
    }
    match t.parse::<u32>() {
        Ok(n) if n >= 1 => Ok(Some(n)),
        _ => Err(format!("MOSAIC_LABEL_SIMS={raw:?} ist keine ganze Zahl >= 1")),
    }
}

/// `MOSAIC_LABEL_SIMS` (OnceLock): Sims der Lehrer-Suchen, leer = `--sims`;
/// ungueltig = `Err` ([`parse_label_sims`]).
pub(crate) fn teacher_sims() -> Result<Option<u32>, String> {
    static CELL: std::sync::OnceLock<Result<Option<u32>, String>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| match std::env::var("MOSAIC_LABEL_SIMS") {
        Err(_) => Ok(None),
        Ok(raw) => parse_label_sims(&raw),
    })
    .clone()
}

// ── DAgger: Lehrer-Labels NACH den Partien (par.10.15) ──────────────────────
//
// `PREREG_entity_search_generations.md` par.10.15: im DAgger-Lauf liegen zwei
// Gewichtssaetze im Prozess (g1 rund 9 MB, Tessa rund 11,5 MB f32), und jeder
// Partie-Faden wechselt zwischen Schueler- und Lehrer-Suche. Gemessen ist ein
// Netzaufruf dabei je Netz rund 2,4-mal so teuer wie allein (10 Faeden); mit
// demselben Netz zweimal geladen ebenfalls, also kein Netz-, sondern ein
// Speicherbefund (HERLEITUNG: zwei Gewichtssaetze passen nicht gemeinsam in
// den L3 eines CCX, 16 MB beim Ryzen 5 3600X). Abhilfe ohne Zugaenderung: die
// Lehrer-Suchen werden waehrend der Partie nur VORGEMERKT (exakter Zustand
// geklont) und nach ALLEN Partien des Aufrufs gesammelt ausgefuehrt, so dass in
// jeder Phase nur ein Gewichtssatz heiss ist. Der Lehrer zieht aus einem eigenen,
// aus Partie-Seed und Halbzug abgeleiteten Strom und spielt keinen Zug; sein
// Ergebnis haengt also nicht davon ab, WANN er sucht (Abnahme: Records bytegleich
// mit und ohne Knopf).

/// `MOSAIC_LABEL_DEFERRED=1` (OnceLock): Lehrer-Labels gesammelt nach den
/// Partien statt im Partie-Faden. Default AUS (Bestand). Nur mit
/// `MOSAIC_LABEL_MODEL` wirksam.
pub(crate) fn teacher_deferred_enabled() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| matches!(std::env::var("MOSAIC_LABEL_DEFERRED").ok().as_deref().map(str::trim), Some("1")))
}

/// Vorgemerkte Lehrer-Suche einer Partie (exakter Zustand VOR dem Zug).
#[derive(Clone)]
pub(crate) enum TeacherJob {
    Drafting { state: GameState, actions: Vec<Action>, move_number: u64 },
    Start { state: GameState, pi: usize },
}

/// Ergebnis einer vorgemerkten Lehrer-Suche.
pub(crate) enum TeacherResolution {
    Drafting(TeacherLabel),
    /// `Some((policy, valid_actions))`, `None` = Lehrer setzt nicht per Suche.
    Start(Option<(Value, Value)>),
}

/// Platzhalter-Feld am Record: Index der vorgemerkten Lehrer-Suche in der
/// Liste dieser Partie. Wird beim Einsetzen des Labels entfernt.
pub(crate) const TEACHER_JOB_KEY: &str = "__teacher_job";

thread_local! {
    /// `Some`, solange im Partie-Faden vorgemerkt wird (DAgger, Knopf an).
    pub(super) static DEFERRED_TEACHER_JOBS: std::cell::RefCell<Option<Vec<TeacherJob>>> =
        const { std::cell::RefCell::new(None) };
}

/// Merkt eine Lehrer-Suche vor, falls in diesem Faden vorgemerkt wird;
/// Rueckgabe = Index in der Partie-Liste, `None` = sofort suchen (Bestand).
pub(super) fn defer_teacher_job(make: impl FnOnce() -> TeacherJob) -> Option<usize> {
    DEFERRED_TEACHER_JOBS.with(|c| {
        let mut c = c.borrow_mut();
        c.as_mut().map(|v| {
            v.push(make());
            v.len() - 1
        })
    })
}

/// Fuehrt eine vorgemerkte Lehrer-Suche aus (dieselben Funktionen wie im
/// Partie-Faden, derselbe Strom aus `game_seed`).
pub(crate) fn resolve_teacher_job(t: &TeacherConfig<'_>, job: &TeacherJob, game_seed: u64) -> TeacherResolution {
    match job {
        TeacherJob::Drafting { state, actions, move_number } => {
            TeacherResolution::Drafting(teacher_drafting_label(t, state, actions, game_seed, *move_number))
        }
        TeacherJob::Start { state, pi } => {
            let tp = StartSearchParams::for_net(
                Some(t.net),
                t.sims,
                &t.search_config,
                t.add_root_noise,
                game_seed ^ TEACHER_SEED_DISTINGUISHER,
            );
            let res = tp.and_then(|tp| {
                crate::net_mcts::with_search_diagnostics_isolated(|| search_start_placement_isolated(&tp, state, *pi))
            });
            TeacherResolution::Start(res.as_ref().map(start_search_label_json))
        }
    }
}

/// Setzt das Ergebnis in den Record mit dem Platzhalter ein (wie im Partie-Faden).
pub(crate) fn apply_teacher_resolution(m: &mut Map<String, Value>, res: TeacherResolution) {
    m.remove(TEACHER_JOB_KEY);
    match res {
        TeacherResolution::Drafting(label) => apply_teacher_label(m, label),
        TeacherResolution::Start(Some((policy, valid))) => {
            m.insert("policy".into(), policy);
            m.insert("valid_actions".into(), valid);
            m.insert("label_source".into(), json!("teacher"));
        }
        TeacherResolution::Start(None) => {}
    }
}

/// Verbotene Kombinationen des Lehrers, VOR dem Lauf geprueft (reine
/// Funktion). Begruendung je Zeile: Wuerfel (erzwungene Platzwahl-Records ohne
/// Suche des Agenten), Ausflug (eigene
/// Partie, eigener Seed; nicht gebaut), PCR (Muenzwurf des Schuelers markiert
/// das Ziel, nicht das des Lehrers). `None` = in Ordnung.
pub(crate) fn teacher_conflict(
    teacher: bool,
    spec_set: bool,
    sims_set: bool,
    dome_dice: bool,
    excursion: bool,
    pcr: bool,
) -> Option<String> {
    if !teacher {
        if spec_set || sims_set {
            return Some("MOSAIC_LABEL_SPEC/MOSAIC_LABEL_SIMS verlangen MOSAIC_LABEL_MODEL (DAgger-Lehrer)".into());
        }
        return None;
    }
    if dome_dice {
        return Some("MOSAIC_LABEL_MODEL schliesst MOSAIC_DOME_DICE=1 aus".into());
    }
    if excursion {
        return Some("MOSAIC_LABEL_MODEL und MOSAIC_EXCURSION_PROB > 0 schliessen sich aus (Ausflug nicht gebaut)".into());
    }
    if pcr {
        return Some("MOSAIC_LABEL_MODEL und PCR (pcr_full_prob) schliessen sich aus".into());
    }
    None
}

/// Passt der Aktionsraum des Lehrers zu dem des Schuelers? Der Record-Zustand
/// entsteht in der Schueler-Partie; Zusatzknoten und K2-Tor haengen an der
/// Netzbreite (`net_supports_extended_action_nodes`/`_stack_stop_node`). Ein
/// Lehrer mit anderem Tor saehe an Stapel-, Mond- und Rueckgabestellen andere
/// legale Aktionen als der Record, sein Ziel liesse sich nicht abbilden.
/// Tessa (414, virtuelles Stop-Logit) und ein 415er-Netz haben dasselbe Tor.
pub(crate) fn teacher_width_conflict(student: &Net, teacher: &Net) -> Option<String> {
    let s = (
        crate::net_mcts::net_supports_extended_action_nodes(student),
        crate::net_mcts::net_supports_stack_stop_node(student),
    );
    let t = (
        crate::net_mcts::net_supports_extended_action_nodes(teacher),
        crate::net_mcts::net_supports_stack_stop_node(teacher),
    );
    (s != t).then(|| {
        format!(
            "DAgger-Lehrer passt nicht zum Schueler: Zusatzknoten/K2-Tor Schueler {s:?}, Lehrer {t:?} \
             (Policy-Breiten {:?} / {:?})",
            student.policy_width(),
            teacher.policy_width()
        )
    })
}

/// Lehrer EINER Partie: Netz, Sims, eigene Suchkonfiguration und die
/// Wurzel-Knoepfe des Laufs (Rauschen/deterministisch wie beim Schueler, damit
/// das Ziel unter demselben Erzeugungsregime entsteht wie ein normales Ziel).
#[derive(Clone, Copy)]
pub(crate) struct TeacherConfig<'n> {
    pub net: &'n Net,
    pub sims: u32,
    pub search_config: SearchConfig,
    pub c_puct: f64,
    pub add_root_noise: bool,
    pub deterministic: bool,
}

/// Lehrer-Ziel einer Drafting-Entscheidung.
#[derive(Debug, Clone)]
pub(crate) struct TeacherLabel {
    pub policy: Vec<Value>,
    pub root_q: Option<f64>,
    /// Zweiter Wurzelwert des Lehrers (`root_win_p`, siehe
    /// `net_mcts::take_last_root_win_p`).
    pub root_win_p: Option<f64>,
    /// Margin-Momente der Lehrer-Wurzel (`root_margin_mean`,
    /// `root_margin_sq_mean`; `net_mcts::take_last_root_margin`, par.5d).
    pub root_margin: Option<(f64, f64)>,
    pub root_child_q: Vec<f64>,
    /// Such-Rueckfall des Lehrers (Ziel = Eins auf Zufallszug).
    pub fallback: bool,
    /// Die Aktion, die die Lehrer-Suche gespielt haette (erster Rueckgabewert
    /// von `net_drafting_policy_with_fallback_flag`, also nach derselben Zugwahl-
    /// Regel wie beim Schueler: tau-argmax ab `MOSAIC_TAU_ARGMAX_FROM_MOVE`
    /// mit dem Stichentscheid der Lehrer-Spec, sonst gesampelt; im Rueckfall
    /// der Zufallszug), als env-dict des Vor-Zustands. `None` bei nur einer
    /// legalen Aktion (kein Entscheid). Geschrieben wird es nur bei
    /// `MOSAIC_RECORD_PLAYED_ACTION=1` (`apply_teacher_label`).
    pub chosen: Option<Value>,
}

/// Lehrer-Suche auf dem exakten Partiezustand `state` (vor dem Zug), mit den
/// legalen Aktionen `actions` des Records. Der Zustand wird geklont und das
/// Tor beider Sitze nach der Lehrer-Breite gesetzt (bei passender Breite, die
/// `run_net_self_play` vorab erzwingt, ein No-Op); weichen die legalen
/// Aktionen trotzdem ab, ist das ein Programmfehler (panic, der Watchdog
/// verwirft die Partie gezaehlt).
pub(crate) fn teacher_drafting_label(
    t: &TeacherConfig<'_>,
    state: &GameState,
    actions: &[Action],
    game_seed: u64,
    move_number: u64,
) -> TeacherLabel {
    let mut st = state.clone();
    let ext = crate::net_mcts::net_supports_extended_action_nodes(t.net);
    let stop = crate::net_mcts::net_supports_stack_stop_node(t.net);
    st.extended_action_nodes = [ext; crate::state::NUM_PLAYERS];
    st.stack_stop_node = [stop; crate::state::NUM_PLAYERS];
    let teacher_actions = drafting_actions(&st);
    assert!(
        teacher_actions == actions,
        "DAgger: legale Aktionen des Lehrers weichen vom Record ab ({} gegen {})",
        teacher_actions.len(),
        actions.len()
    );
    if actions.len() == 1 {
        let a = &actions[0];
        return TeacherLabel {
            policy: vec![json!({ "action": action_to_env_dict(state, a), "prob": 1.0 })],
            root_q: None,
            root_win_p: None,
            root_margin: None,
            root_child_q: Vec::new(),
            fallback: false,
            chosen: None,
        };
    }
    let mut rng = StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
        game_seed ^ TEACHER_SEED_DISTINGUISHER,
        move_number,
    ));
    let sims = crate::net_mcts::round_adjusted_base_sims(&st, t.sims, &t.search_config);
    let ((chosen, policy, root_q, root_child_q, fallback, _kl), root_win_p, root_margin) =
        crate::net_mcts::with_search_diagnostics_isolated(|| {
            let _ = crate::net_mcts::take_last_root_win_p();
            let _ = crate::net_mcts::take_last_root_margin();
            let out = net_drafting_policy_with_fallback_flag(
                t.net, &st, actions, sims, t.c_puct, &mut rng, t.add_root_noise, t.deterministic,
                move_number, None, &t.search_config,
            );
            (out, crate::net_mcts::take_last_root_win_p(), crate::net_mcts::take_last_root_margin())
        });
    // `chosen` wird immer mitgegeben (eine env-dict-Umwandlung je Entscheid,
    // kein RNG-Zug); ob es im Record landet, entscheidet `apply_teacher_label`.
    let chosen = Some(action_to_env_dict(state, &chosen));
    TeacherLabel { policy, root_q, root_win_p, root_margin, root_child_q, fallback, chosen }
}

/// Lehrer-Ziel in einen Drafting-Record schreiben: Policy, `root_q`,
/// `root_child_q` und die Rueckfall-Felder kommen vom Lehrer (die des Schuelers
/// werden entfernt), `label_source: "teacher"`. Alle uebrigen Felder
/// (Zustand, Maske, Mondziel, Streu-Markierungen) bleiben die der Partie.
/// Bei `MOSAIC_RECORD_PLAYED_ACTION=1` zusaetzlich `teacher_action` (die
/// Aktion, die der Lehrer gespielt haette), sonst kein Feld (Bestand). Der
/// nachgelagerte Pfad (`MOSAIC_LABEL_DEFERRED=1`) laeuft ueber
/// `apply_teacher_resolution` ebenfalls hier hindurch.
pub(super) fn apply_teacher_label(m: &mut Map<String, Value>, label: TeacherLabel) {
    m.insert("policy".into(), Value::Array(label.policy));
    m.remove("root_q");
    if let Some(rq) = label.root_q {
        m.insert("root_q".into(), json!(rq));
    }
    m.remove("root_win_p");
    if let Some(p) = label.root_win_p {
        m.insert("root_win_p".into(), json!(p));
    }
    set_root_margin_fields(m, label.root_margin);
    m.remove("root_child_q");
    if let Some(v) = root_child_q_field(&label.root_child_q) {
        m.insert("root_child_q".into(), v);
    }
    m.remove("policy_target_valid");
    m.remove("fallback_random_action");
    if label.fallback {
        m.insert("policy_target_valid".into(), json!(false));
    }
    if let Some(v) = fallback_random_action_field(label.fallback) {
        m.insert("fallback_random_action".into(), v);
    }
    m.insert("label_source".into(), json!("teacher"));
    if record_played_action_enabled() {
        if let Some(a) = label.chosen {
            m.insert("teacher_action".into(), a);
        }
    }
}

// ── Weg C: Abweichungsregel der Self-Play-Erzeugung ──────────────────────────
//
// `PREREG_start_position_seeding.md` par.9c (Quelle: KataGo, Wu 2019,
// arXiv:1902.10565, Anhang D -- dort woertlich zitiert). In einem Anteil der
// Partien weicht GENAU EIN Drafting-Zug von dem ab, was die Suche gespielt
// haette: an einer zufaelligen, exponentiell verteilten Halbzugstelle werden
// mehrere legale Aktionen GLEICHVERTEILT gezogen, jede bekommt EINE
// Netzbewertung ihres Folgezustands, und die beste davon wird gespielt.
// Danach laeuft die Partie ganz normal weiter.
//
// Was hier ausdruecklich NICHT passiert (Abgrenzung zu den Wegen A und B der
// Prereg): es entsteht KEINE zweite Partie und KEIN zweiter Datensatzstrom.
// Das Policy-Ziel des Records an dieser Stelle bleibt die Besuchsverteilung
// der regulaeren Suche -- die laeuft ohnehin, nur die GESPIELTE Aktion wird
// ersetzt. Zweck laut Paper: Trainingsdaten darueber, wie man auf Zuege
// antwortet, die eine volle Suche nie spielen wuerde.
//
// Der Unterschied zur Temperatur (par.9c Punkt 3): breit ziehen, billig
// filtern. Ein offensichtlich schlechter Zug faellt an der Netzbewertung
// heraus; verrauscht wird nur die Auswahl, nicht die Qualitaet.

/// Rumpf von [`play_net_self_play_game`] mit dem Wuerfel-Parameter explizit
/// (Tests setzen ihn ohne Umgebungsvariable). `dome_dice_place_sims`: `None` =
/// Klasse W aus (Bestand), `Some(n)` = an, Platzsuche mit `n` Sims.
/// `dome_dice_last_round` (par.5d): letzte Wuerfelrunde, nur bei W an
/// wirksam ([`DOME_DICE_LAST_ROUND_DEFAULT`] = Bestand).
#[allow(clippy::too_many_arguments)]
pub(super) fn play_net_self_play_game_with_teacher<R: Rng + ?Sized>(
    net: &Net,
    base_sims: u32,
    c_puct: f64,
    scoring_ids: Vec<usize>,
    names: [String; 2],
    first_player: usize,
    game_id: &str,
    rng: &mut R,
    add_root_noise: bool,
    deterministic: bool,
    record_rtv: bool,
    move_heartbeat: Option<&AtomicU64>,
    pcr_full_prob: Option<f64>,
    pcr_cheap_sims: u32,
    game_seed: u64,
    start_state: Option<GameState>,
    search_config: crate::net_mcts::SearchConfig,
    excursion_run: bool,
    dome_dice_place_sims: Option<u32>,
    dome_dice_last_round: u32,
    // DAgger-Lehrer (par.6): `None` = Bestand.
    teacher: Option<TeacherConfig<'_>>,
) -> (Vec<Value>, Option<ExcursionBranch>, bool) {
    // Beide Seiten SIND dasselbe Netz; `deviate_net` ist je Spielerindex
    // gefuehrt (Schleifen-Schnittstelle), hier zweimal `net`.
    let nets: [&Net; 2] = [net, net];
    // Duenner Wrapper um `unified_game_loop` (PREREG_unified_game_loop.md):
    // EIN NetSelfPlayAgent fuer beide Seiten (beide Seiten SIND das Netz),
    // Vorzug BEIDSEITIG (PREREG_ownership_corpus.md §3.1, seit 5992f38 --
    // explizite Konfiguration statt Pfad-Zufall), Tiling-Netz beidseitig
    // (Task #20, Wirkung haengt an `net_tiling_tiebreak` +
    // Rundenfenster in `best_first_step_exact_or_valued`), Labels
    // (rtv/bootstrap) MIT Task-#80/#81-Profiling-Kategorien (`profiled`),
    // Timeout mit `EXTRA_GAME_TIMEOUT_SECS`-Zuschlag (Bugfix-Historie siehe
    // round_transition_deep.rs).
    //
    // Baustein 1 (`MOSAIC_ASYM_VORZUG`, PREREG_asymmetric_curriculum.md
    // par.3): bei INAKTIVEM Knopf bleibt es exakt beim Bestand -- EIN Agent
    // fuer beide Seiten, `preference: true` beidseitig. Bei AKTIVEM Knopf
    // bekommt GENAU EINE Seite (deterministisch aus `game_seed`, siehe
    // [`asym_preference_side`]) `preference: true`, die andere `preference: false` --
    // dafuer sind ZWEI eigene Agenten-Instanzen noetig, weil `preference` ein
    // Konstruktor-Argument von `NetSelfPlayAgent` ist, kein Laufzeit-Parameter
    // von `decide`.
    let asym = asym_preference_active();
    let preference_side = if asym { Some(asym_preference_side(game_seed)) } else { None };
    let preference_p0 = preference_side.map(|s| s == 0).unwrap_or(true);
    let preference_p1 = preference_side.map(|s| s == 1).unwrap_or(true);
    // Weg B: `Some(1)` genau dann, wenn dieser Aufruf ein Ausflug ist --
    // sonst `None` (globales Verhalten, byte-identisch zum Bestand).
    let tau_argmax_override = excursion_tau_argmax_override(excursion_run);
    // Klasse W: Seite je Partie (Bauplan 4.9). Ohne den Knopf: `None`, beide
    // Agenten bekommen `search_config` unveraendert (Bestand).
    let dice_side: Option<usize> = dome_dice_place_sims.map(|_| dome_dice_side(game_seed));
    // par.3b: ALLE Suchen dieser Partie kennen die Wuerfel-Seite (beide
    // Agenten, Startsetzung, Platz- und Rueckgabesuche des erzwungenen Zugs).
    // Ohne Klasse W ist `search_config` unveraendert (Feld bleibt `None`).
    let (search_config, agent_configs) =
        side_search_configs(search_config, dice_side, dome_dice_last_round);
    // par.5e1 Frage 3: Stichentscheid-Seite. Bei AUS (Default) ist
    // `tiebreak_side_configs` die Identitaet und `tiebreak_side` `None`; kein
    // RNG-Zug in keinem Fall (Seite aus dem Hash von `game_seed`). Nie im
    // Ausflug (`run_net_self_play` lehnt die Kombination ab).
    let tiebreak_on = tau_tiebreak_side_enabled() && !excursion_run;
    let tiebreak_side: Option<usize> = tiebreak_on.then(|| tiebreak_side_for(game_seed));
    let (search_config, agent_configs) =
        tiebreak_side_configs(search_config, agent_configs, tiebreak_on, tiebreak_side);
    let agent_config =|player: usize| -> crate::net_mcts::SearchConfig { agent_configs[player] };
    let sims: [u32; 2] = [base_sims, base_sims];
    let agent0 = NetSelfPlayAgent {
        net: nets[0],
        base_sims: sims[0],
        c_puct,
        add_root_noise,
        deterministic,
        pcr_full_prob,
        pcr_cheap_sims,
        preference: preference_p0,
        search_config: agent_config(0),
        tau_argmax_override,
    };
    let agent1 = NetSelfPlayAgent {
        net: nets[1],
        base_sims: sims[1],
        c_puct,
        add_root_noise,
        deterministic,
        pcr_full_prob,
        pcr_cheap_sims,
        preference: preference_p1,
        search_config: agent_config(1),
        tau_argmax_override,
    };
    let player0 = PlayerLoopConfig {
        agent: &agent0,
        tiling_net: Some(nets[0]),
        envelope_tiling_w: search_config.envelope_tiling_w,
        envelope_profile: search_config.envelope_profile,
        envelope_tiling_value_w: search_config.envelope_tiling_value_w,
        apply_via_chosen_action: true,
        column_build_trace: false,
        return_order_mode: search_config.return_order_mode,
        // par.9c, Traegerprinzip: was die Arena spielt, erzeugt das
        // Self-Play. `add_root_noise` folgt dem Drafting-Knopf dieses Laufs
        // -- die Erzeugung darf an der Wurzel streuen, die Arena nicht.
        start_search: StartSearchParams::for_net(
            Some(nets[0]), sims[0], &search_config, add_root_noise, game_seed),
        heuristic_variant: crate::mcts::HeuristicVariant::Hv1,
        // par.16.10, Traegerprinzip wie bei `start_search`: was die Arena
        // spielt, erzeugt das Self-Play.
        net_tiling_tiebreak: search_config.net_tiling_tiebreak,
        tiling_value_select: search_config.tiling_value_select,
        tiling_policy: search_config.tiling_policy,
        tiling_search_sims: search_config.tiling_search_sims,
        round5_tiling_enumeration: search_config.round5_tiling_enumeration,
    };
    let player1 = PlayerLoopConfig {
        agent: &agent1,
        tiling_net: Some(nets[1]),
        envelope_tiling_w: search_config.envelope_tiling_w,
        envelope_profile: search_config.envelope_profile,
        envelope_tiling_value_w: search_config.envelope_tiling_value_w,
        apply_via_chosen_action: true,
        column_build_trace: false,
        return_order_mode: search_config.return_order_mode,
        start_search: StartSearchParams::for_net(
            Some(nets[1]), sims[1], &search_config, add_root_noise, game_seed),
        heuristic_variant: crate::mcts::HeuristicVariant::Hv1,
        net_tiling_tiebreak: search_config.net_tiling_tiebreak,
        tiling_value_select: search_config.tiling_value_select,
        tiling_policy: search_config.tiling_policy,
        tiling_search_sims: search_config.tiling_search_sims,
        round5_tiling_enumeration: search_config.round5_tiling_enumeration,
    };
    // par.5: Greif-Zaehler nur angelegt und verdrahtet, wenn der Knopf aktiv
    // ist -- sonst exakt dieselbe Nebenwirkungsfreiheit wie vorher.
    let greif_counter = std::cell::Cell::new([0u64; 2]);
    // Weg B (par.9f): Reservoir-Zelle IMMER angelegt und verdrahtet -- wie
    // `deviate_net: Some(nets)` unten ist dieser Aufruf der EINZIGE Pfad mit
    // Ausflug, die eigentliche Abschaltung (Default AUS) passiert INNEN
    // (`excursion_gate`s Fruehausstieg bei `MOSAIC_EXCURSION_PROB<=0`), nicht
    // hier ueber einen Bool-Parameter.
    let excursion_cell: std::cell::Cell<Option<ExcursionBranch>> = std::cell::Cell::new(None);
    // Weg B (Umbau 2026-09-07): nur fuer den Ausflug-Aufruf selbst -- er meldet
    // hierher zurueck, ob seine erzwungene Abweichung wirklich zustande kam.
    let excursion_deviated: std::cell::Cell<bool> = std::cell::Cell::new(false);
    let cfg = GameLoopConfig {
        // Self-Play: Bestandswert als Haenger-Alarm; der Watchdog in
        // `run_net_self_play` liegt `WATCHDOG_MARGIN_SECS` darueber. par.7c:
        // nach der groesseren Sims-Zahl beider Seiten (ohne Gegner = Bestand).
        hang_alarm_secs: net_game_timeout_secs(sims[0].max(sims[1]) + teacher.map_or(0, |t| t.sims))
            + crate::round_transition_deep::EXTRA_GAME_TIMEOUT_SECS,
        max_steps: MAX_GAME_STEPS,
        seed_from_steps: false,
        game_seed,
        move_heartbeat,
        labels: Some(LabelSamplingConfig { net, record_rtv, profiled: true }),
        mode: LoopMode::Records { game_id },
        players: [player0, player1],
        preference_hits: if asym { Some(&greif_counter) } else { None },
        start_state,
        // Weg C (par.9c): der EINZIGE Pfad mit Abweichung. Default AUS
        // (`MOSAIC_DEVIATE_PROB=0`) ist byte-identisch zum Bestand. par.7:
        // je Seite das Netz dieser Seite.
        deviate_net: Some(nets),
        excursion_branch: Some(&excursion_cell),
        // Weg B (Umbau 2026-09-07): NUR der Ausflug-Aufruf selbst erzwingt
        // an seinem ersten Halbzug eine Abweichung -- die Hauptpartie nicht.
        is_excursion: excursion_run,
        excursion_deviated: if excursion_run { Some(&excursion_deviated) } else { None },
        // Klasse W: Seite per Hash aus dem Partie-Seed, Platzsuche mit eigenem
        // Budget, Rueckgabesuche mit den Sockel-Sims dieser Partie.
        dome_dice: dome_dice_place_sims.map(|place_sims| DomeDiceConfig {
            side: dome_dice_side(game_seed),
            net,
            place_sims,
            return_sims: base_sims,
            c_puct,
            search_config,
        }),
        // par.5e1: nur das Stempelfeld; der Modus sitzt in `agent_configs`.
        tiebreak_side,
        teacher,
    };
    let out = match unified_game_loop(scoring_ids, names, first_player, rng, cfg) {
        LoopOutput::Records(r) => r,
        LoopOutput::Summary(_) => unreachable!("Records-Modus konfiguriert"),
    };
    // par.5 (Sperre): "wie oft greift der Bauer" muss je Seite ausgewiesen
    // werden. ENTSCHEIDUNG eprintln statt Record-Feld (Begruendung im
    // Abschlussbericht dieses Auftrags): das Trainings-Record-Schema hat
    // mehrere Python-Konsumenten (self_play.py/neural_net.py/train.py), ein
    // zusaetzliches Feld auf JEDEM Step-Record waere ein Format-Eingriff mit
    // unklarer Downstream-Wirkung. Additiv NUR bei aktivem Knopf, ein
    // Prozess-Log statt eines Korpus-Feldes.
    if asym {
        let counts = greif_counter.get();
        let forced_side = preference_side.unwrap_or(usize::MAX);
        eprintln!(
            "[asym_vorzug] game_id={game_id} seed={game_seed} zwangsseite={forced_side} greift_p0={} greift_p1={}",
            counts[0], counts[1]
        );
    }
    // Dritter Rueckgabewert: taugt dieser Ausflug? Fuer Nicht-Ausflug-Aufrufe
    // bedeutungslos (immer `false`), der Aufrufer wertet ihn nur beim Ausflug aus.
    (out, excursion_cell.take(), excursion_deviated.get())
}
