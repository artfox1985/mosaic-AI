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

/// Bestands-Einstieg ohne Lehrer: [`play_net_self_play_game_teacher`] mit
/// `teacher = None`.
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
    game_seed: u64,
    start_state: Option<GameState>,
    search_config: crate::net_mcts::SearchConfig,
    excursion_run: bool,
) -> (Vec<Value>, Option<ExcursionBranch>, bool) {
    play_net_self_play_game_teacher(
        net, base_sims, c_puct, scoring_ids, names, first_player, game_id, rng, add_root_noise,
        deterministic, record_rtv, move_heartbeat, pcr_full_prob, pcr_cheap_sims, game_seed,
        start_state, search_config, excursion_run, None,
    )
}

/// Rumpf von [`play_net_self_play_game`] mit DAgger-Lehrer (par.6).
#[allow(clippy::too_many_arguments)]
pub(super) fn play_net_self_play_game_teacher<R: Rng + ?Sized>(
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
    // DAgger-Lehrer (par.6): `None` = Bestand; nie im Ausflug (Ablehnung
    // in `run_net_self_play`).
    teacher: Option<TeacherConfig<'_>>,
) -> (Vec<Value>, Option<ExcursionBranch>, bool) {
    // Klasse W (`PREREG_asymmetric_selfplay.md` par.2): der Knopf wird HIER
    // gelesen, die Schleife bekommt nur das Ergebnis. Nie im Ausflug (F8: die
    // Kombination ist verboten, `run_net_self_play` lehnt sie ab; der Ausflug
    // erbte die Wuerfel-Seite ohnehin nicht, Bauplan 11a F8).
    let dome_dice_place_sims = (dome_dice_enabled() && !excursion_run).then(dome_dice_sims);
    // par.5d: die Rundengrenze nur lesen, wenn Klasse W in dieser Partie an ist.
    let dome_dice_last_round_value =
        if dome_dice_place_sims.is_some() { dome_dice_last_round() } else { DOME_DICE_LAST_ROUND_DEFAULT };
    play_net_self_play_game_with_teacher(
        net, base_sims, c_puct, scoring_ids, names, first_player, game_id, rng, add_root_noise,
        deterministic, record_rtv, move_heartbeat, pcr_full_prob, pcr_cheap_sims, game_seed,
        start_state, search_config, excursion_run, dome_dice_place_sims, dome_dice_last_round_value,
        teacher.filter(|_| !excursion_run),
    )
}

/// Bestands-Einstieg ohne Lehrer (Tests, Ausflug): [`play_net_self_play_game_with_teacher`]
/// mit `teacher = None`.
#[cfg(test)]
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
    play_net_self_play_game_with_teacher(
        net, base_sims, c_puct, scoring_ids, names, first_player, game_id, rng, add_root_noise,
        deterministic, record_rtv, move_heartbeat, pcr_full_prob, pcr_cheap_sims, game_seed,
        start_state, search_config, excursion_run, dome_dice_place_sims, dome_dice_last_round,
        None,
    )
}
