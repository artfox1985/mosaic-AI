//! Konfigurationstypen der Partie-Schleife (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Ausgabe-Modus der Schleife.
pub(super) enum LoopMode<'a> {
    /// Trainings-Records je Schritt inkl. Endergebnis-Stempel
    /// (`play_one_game`, `play_net_self_play_game`).
    Records { game_id: &'a str },
    /// EIN Summary-JSON je Partie (`play_net_game`, `play_net_vs_net_game`);
    /// `log_games=true` haengt `game_seed`/`first_player`/`names`/`log` an
    /// (Log-Paritaet zu server.py/analyze_game_log.py, Auftrag 2026-08-11).
    Summary { log_games: bool },
}

/// Konfiguration EINES Spielers (Brett-Index = Array-Index in
/// [`GameLoopConfig::players`]).
#[derive(Clone, Copy)]
pub(super) struct PlayerLoopConfig<'a> {
    pub(super) agent: &'a dyn DraftingAgent,
    /// Netz fuer die Tiling-Phase (`resolve_tiling_step`) -- `None` = reiner
    /// DFS-Solver. Task #20: in `play_net_game` NUR die Netz-Seite, in
    /// `play_net_vs_net_game`/`play_net_self_play_game` beide, in
    /// `play_one_game` keine (dessen Zuege bleiben komplett Heuristik).
    pub(super) tiling_net: Option<&'a Net>,
    /// K3 (d), `PREREG_geometric_envelope.md` par.8.3: `W_TILE` und Profil
    /// dieser SEITE fuer den Tiling-Entscheid (aus ihrer `SearchConfig`;
    /// Heuristik-Seiten 0,0 = Bestandspfad). Pro Seite, damit ein Netz mit
    /// gegen dasselbe Netz ohne Gelaender messbar ist (kein Spiegelmatch).
    pub(super) envelope_tiling_w: f64,
    pub(super) envelope_profile: [f64; 5],
    /// par.8.6: `W_VAL` dieser Seite (Value-Anteil im Tiling-Score).
    pub(super) envelope_tiling_value_w: f64,
    /// `true` -> `apply_chosen_action` (sequenzielle Stapel-Zieh-Aufloesung,
    /// Netz-Spielpfade), `false` -> `game.apply_drafting` (Heuristik-Seiten;
    /// dort reicht die Einzelaktion, Folge-Entscheidungen kommen ueber den
    /// naechsten Schleifendurchlauf -- Nutzer-Vorgabe, siehe Historie in
    /// `play_net_game`).
    pub(super) apply_via_chosen_action: bool,
    /// `[SB]`-Trace-Zeilen ins Spiel-Log (Nutzer-Ergaenzung 2026-08-13) --
    /// bisher NUR die Netz-Seite von `play_net_game`; `trace_line` selbst
    /// ist No-Op ohne `MOSAIC_SPALTENBAU_TRACE`/`MOSAIC_SPALTENBAU`.
    pub(super) column_build_trace: bool,
    /// `PREREG_dome_return_order.md` par.4: Rueckgabe-Reihenfolge der nicht
    /// gewaehlten Kuppelplatten DIESER SEITE (0 Ziehreihenfolge, 1
    /// netzbewertet, 2 Heuristik). Aus ihrer `SearchConfig`; die
    /// Heuristik-Seiten stehen auf 0 (der Anker liest den Knopf nicht, par.4).
    /// Nur wirksam, wo `apply_via_chosen_action` gilt -- die Heuristik-Seiten
    /// gehen ueber `game.apply_drafting` und loesen den Stapelzug gar nicht
    /// hier auf. Modus 1 braucht zusaetzlich `tiling_net`, das Netz dieser
    /// Seite.
    pub(super) return_order_mode: u8,
    /// `PREREG_start_dome_choice.md` par.9c: Startsetzung DIESER SEITE per
    /// Suche statt per Handregel. `None` = Bestand (Handregel) -- so bei
    /// jeder Heuristik-Seite UND bei jeder Netz-Seite mit
    /// `start_by_search == 0` (Default). Gebaut ueber
    /// [`StartSearchParams::for_net`], damit die Bedingung nur an EINER
    /// Stelle steht.
    pub(super) start_search: Option<StartSearchParams<'a>>,
    /// Heuristik-Variante fuer die TILING-Aufloesung DIESER SEITE
    /// (`resolve_tiling_step_with_variant`). An allen Bestands-Konstruktions-
    /// stellen `Hv1`; nur der hv3-Self-Play setzt `Hv3`.
    pub(super) heuristic_variant: crate::mcts::HeuristicVariant,
    /// `PREREG_round_transition_search_sampling.md` par.16.10: Netz-
    /// Stichentscheid im Tiling DIESER SEITE (aus ihrer `SearchConfig`).
    /// [`crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT`] (= 1) ist der
    /// Bestand -- die Heuristik-Seiten stehen ebenfalls darauf, bei ihnen ist
    /// der Zweig ohnehin strukturell aus (`tiling_net: None`, also kein
    /// Evaluator, siehe Anker-Befund in par.16.11). Pro Seite, damit ein Netz
    /// MIT gegen dasselbe Netz OHNE Stichentscheid messbar ist.
    pub(super) net_tiling_tiebreak: u32,
    /// `PREREG_entity_search_generations.md` par.4i S0: Tiling-Abschluss DIESER
    /// SEITE per Netzwert ([`resolve_tiling_step_value_select`]) in Runde 1-4,
    /// aus ihrer `SearchConfig::tiling_value_select`. `false` = Bestand; wirkt
    /// nur mit `tiling_net`. Heuristik-Seiten und Pfade ohne Spec stehen auf
    /// `false`.
    pub(super) tiling_value_select: bool,
    /// `PREREG_entity_net_tiling.md` par.4i-b S1: Zellwahl DIESER SEITE per
    /// Netz-Policy ([`s1_choose_tiling_cell`]) an Platzierungsschritten in
    /// Runde 1-4, aus ihrer `SearchConfig::tiling_policy`. `false` = Bestand;
    /// wirkt nur mit `tiling_net` UND Tor
    /// [`crate::net_mcts::net_supports_tiling_policy`].
    pub(super) tiling_policy: bool,
    /// `PREREG_entity_net_tiling.md` par.4i S2: Sims der Tiling-Minisuche
    /// DIESER SEITE ([`apply_s2_to_step`]), aus `SearchConfig::tiling_search_sims`.
    /// `0` = Bestand; wirkt nur mit `tiling_net` UND demselben Tor wie S1, in
    /// Runde 1-4, und hat dann Vorrang vor `tiling_policy`.
    pub(super) tiling_search_sims: u32,
    /// `PREREG_entity_net_tiling.md` par.4i-c SR5: Runde-5-Tiling DIESER SEITE
    /// per Abschluss-Aufzaehlung nach hoechstem Endstand
    /// ([`resolve_tiling_step_round5_enumeration`]), aus
    /// `SearchConfig::round5_tiling_enumeration`. `false` = Bestand
    /// (`best_first_step_round5`). Braucht kein `tiling_net`; Heuristik-Seiten
    /// und Pfade ohne Spec stehen auf `false` (Anker unberuehrt).
    pub(super) round5_tiling_enumeration: bool,
}

impl PlayerLoopConfig<'_> {
    /// Tiling-Knoepfe dieser Seite als Buendel (par.8.3/8.6).
    pub(super) fn envelope_params(&self) -> crate::envelope::EnvelopeTilingParams {
        crate::envelope::EnvelopeTilingParams {
            w_tile: self.envelope_tiling_w,
            w_val: self.envelope_tiling_value_w,
            profile: self.envelope_profile,
        }
    }
}

/// Gesamt-Konfiguration der vereinheitlichten Schleife.
pub(super) struct GameLoopConfig<'a> {
    /// Haenger-ALARM: Wanduhr-Deckel je Partie (seit 2026-10-01 nicht mehr
    /// die eigentliche Abbruchbedingung, siehe [`MAX_GAME_STEPS`]). Arena-
    /// Wrapper: [`net_arena_hang_alarm_secs`]; Self-Play-Wrapper: die
    /// Bestandswerte (`heuristic_game_timeout_secs`/`net_game_timeout_secs`,
    /// ggf. + `EXTRA_GAME_TIMEOUT_SECS`), weil der Watchdog daran haengt.
    pub(super) hang_alarm_secs: u64,
    /// Deterministisches Schrittlimit; alle Produktions-Wrapper setzen
    /// [`MAX_GAME_STEPS`], nur Tests setzen kleinere Werte.
    pub(super) max_steps: u32,
    /// Such-Seed-Zaehler-Konvention (PREREG_search_rng_split.md):
    /// `true` -> Alle-Schritte-Zaehler `steps` (StartPlacement+Drafting+
    /// Tiling, Arena-Pfade), `false` -> 1-basierter Nur-Drafting-Zaehler
    /// `move_number` (Self-Play-Pfade). Historisch gewachsene Differenz --
    /// hier als explizite Konfiguration getragen, damit die Golden-Records
    /// beider Familien bit-identisch bleiben.
    pub(super) seed_from_steps: bool,
    /// Seed, mit dem der Aufrufer den Partie-`rng` erzeugt hat (Basis der
    /// `derive_search_seed`-Ableitung; im Summary-Modus zusaetzlich
    /// Log-Metadatum).
    pub(super) game_seed: u64,
    /// Task #71: Zug-Heartbeat (nur Self-Play-Pfade, sonst `None`).
    pub(super) move_heartbeat: Option<&'a AtomicU64>,
    /// Rundenuebergangs-Labels (rtv/bootstrap), siehe [`LabelSamplingConfig`].
    pub(super) labels: Option<LabelSamplingConfig<'a>>,
    pub(super) mode: LoopMode<'a>,
    pub(super) players: [PlayerLoopConfig<'a>; 2],
    /// Baustein 1 (`PREREG_asymmetric_curriculum.md` par.5): optionaler
    /// Zaehler, wie oft die Bauer-Vorzugskette ([`builder_drafting_preference`])
    /// je Seite tatsaechlich einen Kandidaten geliefert hat (`DraftingDecision::
    /// preference.is_some()`), Index = Spielerindex. `None` (alle Aufrufer ausser
    /// `play_net_self_play_game` unter `MOSAIC_ASYM_VORZUG`) = kein Zaehlen,
    /// keine Nebenwirkung -- byte-identisches Bestandsverhalten. `Cell` statt
    /// `AtomicU64`-Paar: die Schleife laeuft sequenziell in EINEM Thread (kein
    /// Rayon-Zugriff auf denselben Zaehler), gleiche Wahl wie `GAME_WEIGHT`
    /// in net_mcts.rs.
    pub(super) preference_hits: Option<&'a std::cell::Cell<[u64; 2]>>,
    /// Startpositions-Seeding (`PREREG_start_position_seeding.md` par.3):
    /// `Some(state)` -> die Partie beginnt an DIESEM (bereits
    /// deserialisierten) Zustand statt bei `Game::start`;
    /// `scoring_ids`/`names`/`first_player` der Schleife werden dann
    /// ignoriert, sie stecken im Zustand. `None` (alle Bestandsaufrufer)
    /// = byte-identisches Bestandsverhalten.
    pub(super) start_state: Option<GameState>,
    /// Weg C (`PREREG_start_position_seeding.md` par.9c): Netz, mit dem die
    /// Kandidaten der EINEN Abweichung je Partie bewertet werden. `Some(net)`
    /// NUR im Netz-Self-Play (`play_net_self_play_game`) -- die Arena-Pfade
    /// und der Heuristik-Self-Play setzen `None` und lesen die
    /// `MOSAIC_DEVIATE_*`-Knoepfe damit gar nicht erst. Auch im Self-Play ist
    /// der Default (`MOSAIC_DEVIATE_PROB=0`) byte-identisch zum Bestand,
    /// siehe [`deviation_site`].
    ///
    /// Zaehlung bei geseedetem Start (`start_state`): `move_number` UND
    /// `round_move_index` beginnen auch dort bei 1, die Abweichungsstelle
    /// zaehlt also ab dem ERSTEN Zug der Fortsetzung, nicht ab dem Anfang
    /// der Ursprungspartie. Bei `round_move_index` heisst das ausserdem:
    /// eine mitten in einer Runde geseedete Fortsetzung zaehlt ihre erste
    /// Entscheidung als Index 1, nicht als den Index, den sie in der
    /// Ursprungspartie haette.
    ///
    /// Je Spielerindex ein Netz (Exploiter-Gegner, PREREG_asymmetric_selfplay.md
    /// par.7): die Kandidaten bewertet das Netz der Seite, die gerade abweicht.
    /// Ohne Gegner tragen beide Eintraege dasselbe Netz (Bestand).
    pub(super) deviate_net: Option<[&'a Net; 2]>,
    /// Weg B (`PREREG_start_position_seeding.md` par.9f): ist DIESER Aufruf
    /// selbst ein Ausflug? `true` NUR fuer den Ausflug-Aufruf in
    /// `run_net_self_play` -- dann weicht die Schleife an Halbzug
    /// [`EXCURSION_DEVIATION_MOVE`] ERZWUNGEN ab (siehe
    /// [`excursion_deviates_here`]), unabhaengig von `MOSAIC_DEVIATE_PROB`.
    /// `false` (alle uebrigen Aufrufer) = byte-identisches
    /// Bestandsverhalten: der Zweig wird nie betreten, es wird keine
    /// Zufallszahl gezogen.
    pub(super) is_excursion: bool,
    /// Weg B: meldet zurueck, ob die erzwungene Abweichung TATSAECHLICH
    /// stattgefunden hat. Sie kann ausfallen -- der Vorzugs-Waechter greift
    /// (`d.preference.is_some()`), oder `deviation_best_action` findet keinen
    /// Kandidaten (weniger als zwei legale Aktionen, oder nach dem Ausschluss
    /// des Suchzugs bleibt keine uebrig, par.9k). Dann spielt der Ausflug die
    /// Abzweigstellung nur GREEDY nach; weil die Hauptpartie in den
    /// Weg-B-Klassen ebenfalls greedy laeuft (`--tau-argmax-from-move 1`),
    /// waere sein Ergebnis eine exakte DUBLETTE ihrer Fortsetzung. Solche
    /// Ausfluege verwirft der Aufrufer, statt den Korpus mit Kopien zu
    /// fuellen. `None` fuer alle Nicht-Ausflug-Aufrufe.
    pub(super) excursion_deviated: Option<&'a std::cell::Cell<bool>>,
    /// Weg B (`PREREG_start_position_seeding.md` par.9f): Nebenausgabe des
    /// per gewichtetem Reservoir-Sampling gezogenen Ausflug-Kandidaten
    /// (Cell-Muster wie `preference_hits` oben). Die Schleife BESCHREIBT die
    /// Zelle waehrend des Samplings (siehe `EXCURSION_SEED_DISTINGUISHER`-
    /// Kommentar), der Aufrufer LIEST sie NACH `unified_game_loop`s
    /// Rueckkehr aus (`.take()`). `Some(cell)` NUR im Netz-Self-Play
    /// (`play_net_self_play_game`) -- Arena-Pfade und Heuristik-Self-Play
    /// setzen `None` und lesen die `MOSAIC_EXCURSION_*`-Knoepfe damit gar
    /// nicht erst. Auch im Self-Play ist der Default
    /// (`MOSAIC_EXCURSION_PROB=0`) byte-identisch zum Bestand, siehe
    /// [`excursion_gate`]. Seit PREREG_targeted_branching.md par.7 traegt die
    /// Zelle neben der Stellung die Policy-Diskrepanz der Abzweigstelle
    /// ([`ExcursionBranch`]).
    pub(super) excursion_branch: Option<&'a std::cell::Cell<Option<ExcursionBranch>>>,
    /// Klasse W (`PREREG_asymmetric_selfplay.md` par.2): `Some` NUR im
    /// Netz-Self-Play bei `MOSAIC_DOME_DICE=1` (und nie im Ausflug, F8). `None`
    /// (alle uebrigen Aufrufer und Default AUS) = byte-identischer Bestand:
    /// kein Ausloeser, kein Record-Feld, keine Diagnosezeile.
    pub(super) dome_dice: Option<DomeDiceConfig<'a>>,
    /// Stichentscheid-Seite (`PREREG_asymmetric_selfplay.md` par.5e1 Frage 3):
    /// Spielerindex der Seite mit `tau_tiebreak_q`-Modus, `Some` NUR im
    /// Netz-Self-Play bei `MOSAIC_TAU_TIEBREAK_SIDE=1`. Die Schleife stempelt
    /// daraus `tiebreak_side` auf JEDEN Record der Partie; der Modus selbst sitzt
    /// in der `SearchConfig` des Agenten. `None` = Bestand, kein Feld.
    pub(super) tiebreak_side: Option<usize>,
    /// DAgger-Lehrer (PREREG_entity_search_generations.md par.6): `Some` NUR im
    /// Netz-Self-Play bei gesetztem `MOSAIC_LABEL_MODEL`. Dann bekommt jeder
    /// Drafting-Record (und der gesuchte Start-Record) das Ziel des Lehrers und
    /// jeder Record `label_source`. `None` = Bestand, keine Suche, kein Feld.
    pub(super) teacher: Option<TeacherConfig<'a>>,
}

/// Ausgabe der vereinheitlichten Schleife (je [`LoopMode`]-Variante).
pub(super) enum LoopOutput {
    Records(Vec<Value>),
    Summary(Value),
}
