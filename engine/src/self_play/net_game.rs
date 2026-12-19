//! Netz-Self-Play-Partien ohne und mit Würfel/Lehrer-Einstieg (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Ein netzgeführtes Self-Play-Spiel. Wie `play_one_game`, aber Drafting per
/// Netz-PUCT (Priors vom Netz, Blatt per `leaf`) mit rohen Visit-Targets.
/// `record_rtv` (Task #85, rtv-Ablation Phase 2): siehe `play_one_game`s
/// gleichnamiger Parameter -- gated NUR das `round_transition_value`-Sampling
/// (~81% der Self-Play-Kosten laut Task #80/#81-Profiling), `bootstrap_value`
/// bleibt unabhaengig davon erhalten.
///
/// `pcr_full_prob`/`pcr_cheap_sims` (Task #14, Playout-Cap-Randomization,
/// 2026-08-02, KataGo-Vorbild): additiv, Default (aus `run_net_self_play`)
/// `pcr_full_prob=None` = AUS, dann BYTE-IDENTISCHES Verhalten zu vorher --
/// kein Münzwurf, kein neues JSON-Feld, jeder Drafting-Zug bekommt wie
/// bisher eine Voll-Suche mit `base_sims`. Ist `pcr_full_prob=Some(p)`
/// gesetzt, wird je ECHTEM Drafting-Entscheid (`actions.len() > 1`, exakt
/// dieselbe Bedingung wie die bestehende Ein-Aktion-Kurzschluss-Zeile) EIN
/// Münzwurf aus `rng` gezogen (also aus dem PARTIE-EIGENEN, per Spiel-Seed
/// deterministischen RNG-Strom -- gleiches Muster wie `moon_order_target`/
/// `weighted_index` weiter unten, keine separate/neue Zufallsquelle): mit
/// Wahrscheinlichkeit `p` eine Voll-Suche (`base_sims`, Policy-Ziel wie
/// bisher verlaesslich), sonst eine guenstige Suche (`pcr_cheap_sims`,
/// Policy-Ziel MINDERER Qualitaet -- markiert per additivem
/// `"policy_target_valid": false`-Feld im Record, siehe unten).
///
/// WICHTIG (Qualitaets-Tradeoff, KataGo-Praezedenz): die guenstige
/// Cheap-Suche liefert einen schwaecheren Policy-Ziel-Vektor (weniger Sims
/// -> flacheres Sequential-Halving, siehe `gumbel_top_m_for_budget`) als
/// eine Voll-Suche -- das ist ein BEWUSST akzeptierter Tradeoff, kein Bug:
/// die einzelne Cheap-Zug-Qualitaet sinkt, aber die Anzahl an
/// Value-Samples (Spielausgang-Labels, die JEDE Position bekommt,
/// unabhaengig von Voll- oder Cheap-Suche -- `root_q`/`scores`/`winner`
/// bleiben in BEIDEN Zweigen vorhanden) pro Wall-Clock-Stunde steigt
/// deutlich, weil Cheap-Suchen viel billiger sind als Voll-Suchen. KataGo
/// hat dieselbe Abwaegung getroffen (mehr, aber im Schnitt etwas
/// schwaechere Selbstspiel-Positionen schlagen weniger, aber staerkere).
/// `root_q` selbst ist von dieser Qualitaetsfrage KONZEPTIONELL nicht
/// betroffen: JEDE Suche (voll oder cheap) hat eine Wurzel,
/// `net_drafting_policy` liefert `root_q` in beiden Faellen ueber
/// `net_mcts::net_root_child_stats_and_policy` (siehe dortige Root-Q-Logik).
/// **Fund + Korrektur (2026-08-02):** ein erster Rauchtest waehrend dieses
/// Auftrags MELDETE eine vermeintliche ~20%-Root-Q-Luecke bei Mehr-Aktionen-
/// Drafting-Entscheiden -- das war jedoch ein MESSFEHLER im Diagnose-Skript
/// selbst, kein Engine-Verhalten: es zaehlte `tiling_step`-Records (haben
/// ebenfalls "policy"/"valid_actions", durchlaufen aber NIE
/// `net_drafting_policy` -- `root_q` fehlt dort BY DESIGN, ca. 27% aller
/// Records laut STATUS.md-Kennzahlen vom 2026-07-28) faelschlich als
/// "Mehr-Aktionen-Drafting-Entscheide" mit. Nach Korrektur (Tiling-/
/// StartPlacement-Records sauber ausgeschlossen, per Aktionstyp
/// unterschieden -- Tiling: `"type"` ∈ {"tiling","use_chips","end_tiling"},
/// StartPlacement: alle Eintraege `"is_start":true`) lag die Root-Q-
/// Abdeckung fuer ECHTE Mehr-Aktionen-Drafting-Entscheide SCHON VOR jeder
/// Code-Aenderung bei 100% -- direkt bestaetigt durch 863 instrumentierte
/// `net_drafting_policy`-Aufrufe (0 mit `root_q=None`), UND nach Korrektur
/// des Diagnose-Skripts (4 Spiele, `v19_2d_best`, `base_sims=600`): PCR AUS
/// 434/434 (100%); PCR AN (`p=0.25`, `cheap=150`) 424/424 (100%; davon 86
/// voll, 338 cheap, je 100%).
///
/// `net_drafting_policy`s eigener Fallback (`stats.is_empty() ||
/// !(total > 0.0)`, greift wenn der Baum keine brauchbare Kind-
/// Besuchsverteilung liefert und die Zugwahl auf eine zufaellige legale
/// Aktion zurueckfaellt) warf trotzdem bis 2026-08-02 ein eventuell bereits
/// berechnetes `Some(root_q)` weg -- BEHOBEN (siehe dortiger Kommentar),
/// bleibt als Korrektheits-Fix drin, obwohl der Zweig in der Praxis nie
/// beobachtet wurde (Memory `feedback_correctness_over_measured_benefit`).
/// Die tatsaechlich gespielte Aktion war und bleibt davon unberuehrt. Nur
/// der EIN-Aktion-Kurzschluss (keine echte Suche) liefert weiterhin IMMER
/// `None`, das ist by design.
/// Task #14 (Playout-Cap-Randomization, 2026-08-02): reiner Muenzwurf-
/// Entscheid fuer EINEN Drafting-Zug, ausgelagert aus
/// `play_net_self_play_game`s Zug-Schleife, damit er ISOLIERT (ohne volles
/// Self-Play-Spiel) unit-testbar ist -- ein komplettes Spiel ist wegen der
/// wall-clock-deadline-basierten `round_transition_deep`-Stichproben nicht
/// lauflaengen-deterministisch (unabhaengig von PCR, siehe Aufrufstellen-
/// Kommentar), ein isolierter Funktionsaufruf mit einem lokal geseedeten RNG
/// dagegen schon.
///
/// - `pcr_full_prob=None` (PCR aus): `None` zurueck, `rng` bleibt UNBERUEHRT
///   (kein Aufruf von `rng.random()`) -- Voraussetzung fuer additive/
///   byte-identische Nebenwirkung bei PCR aus.
/// - `n_actions <= 1` (kein echter Entscheid -- das einzige legale Ziel ist
///   ohnehin exakt): `Some(true)`, ebenfalls OHNE `rng`-Verbrauch (gleiche
///   Kurzschluss-Bedingung wie die Ein-Aktion-Zeile im Aufrufer).
/// - Sonst: genau EIN `rng.random::<f64>()`-Aufruf, `Some(true)` mit
///   Wahrscheinlichkeit `p`, sonst `Some(false)`.
pub(super) fn pcr_decide_full<R: Rng + ?Sized>(pcr_full_prob: Option<f64>, n_actions: usize, rng: &mut R) -> Option<bool> {
    pcr_full_prob.map(|p| n_actions <= 1 || rng.random::<f64>() < p)
}

/// Bestands-Einstieg: liest den Wuerfel-Knopf und ruft
/// [`play_net_self_play_game_with_dice`].
#[allow(clippy::too_many_arguments)]
pub(super) fn play_net_self_play_game<R: Rng + ?Sized>(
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
    // PREREG_search_rng_split.md: siehe `play_one_game`s gleichnamiger
    // Parameter -- der Seed, mit dem der Aufrufer `rng` erzeugt hat
    // (`run_net_self_play`s `per_game_seed`). Zusammen mit `move_number`
    // (bereits vorhandener 1-basierter Halbzug-Zaehler, siehe dessen
    // Deklaration unten) baut jeder echte Drafting-Entscheid daraus einen
    // EIGENEN Such-RNG statt weiterhin den Partie-`rng` zu verbrauchen.
    game_seed: u64,
    // Startpositions-Seeding (PREREG_start_position_seeding.md par.3):
    // `None` = Bestandsverhalten (Partie ab `Game::start`).
    start_state: Option<GameState>,
    // PREREG_agent_encapsulation.md par.3/par.4 Punkt 4: EIN Spec fuer beide
    // Seiten (beide Seiten SIND dasselbe Netz).
    search_config: crate::net_mcts::SearchConfig,
    // Weg B (`PREREG_start_position_seeding.md` par.9f, Bauform seit dem
    // Umbau 2026-09-07): `true` NUR fuer den Ausflug-eigenen Aufruf
    // (`run_net_self_play`s `play`-Abschluss). Der Ausflug bekommt damit
    // BEIDES auf einmal, weil beides zusammengehoert:
    //   1. `tau_argmax_override = Some(1)` -- ab seinem ersten Halbzug
    //      argmax statt Sampling, unabhaengig vom GLOBALEN
    //      `MOSAIC_TAU_ARGMAX_FROM_MOVE` (Weg A, wirkt auf die Hauptpartie);
    //   2. `GameLoopConfig::is_excursion = true` -- an genau diesem ersten
    //      Halbzug EINE erzwungene Abweichung (`deviation_best_action`).
    // EIN Parameter statt zweier, damit die beiden Haelften nicht
    // auseinanderlaufen koennen. `false` fuer die Hauptpartie und alle
    // uebrigen Aufrufer = byte-identisches Bestandsverhalten.
    excursion_run: bool,
) -> (Vec<Value>, Option<ExcursionBranch>, bool) {
    // Klasse W (`PREREG_asymmetric_selfplay.md` par.2): der Knopf wird HIER
    // gelesen, die Schleife bekommt nur das Ergebnis. Nie im Ausflug (F8: die
    // Kombination ist verboten, `run_net_self_play` lehnt sie ab; der Ausflug
    // erbte die Wuerfel-Seite ohnehin nicht, Bauplan 11a F8).
    let dome_dice_place_sims = (dome_dice_enabled() && !excursion_run).then(dome_dice_sims);
    // par.5d: die Rundengrenze nur lesen, wenn Klasse W in dieser Partie an ist.
    let dome_dice_last_round_value =
        if dome_dice_place_sims.is_some() { dome_dice_last_round() } else { DOME_DICE_LAST_ROUND_DEFAULT };
    play_net_self_play_game_with_dice(
        net, base_sims, c_puct, scoring_ids, names, first_player, game_id, rng, add_root_noise,
        deterministic, record_rtv, move_heartbeat, pcr_full_prob, pcr_cheap_sims, game_seed,
        start_state, search_config, excursion_run, dome_dice_place_sims, dome_dice_last_round_value,
    )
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
pub(super) fn play_net_self_play_game_with_dice<R: Rng + ?Sized>(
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
        hang_alarm_secs: net_game_timeout_secs(sims[0].max(sims[1]))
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
