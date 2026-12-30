//! Deklarative Registratur ALLER `MOSAIC_*`-Laufzeit-Knoepfe (Architektur-
//! Fahrplan Punkt 3, Nutzer-Auftrag 2026-08-15).
//!
//! EINE Tabelle ([`KNOBS`]): Name, Default, Status (aktiv/diagnose/tot),
//! Kurzzweck (mit Pruefstelle `datei:zeile`, Stand 2026-08-15), Beleg-/
//! Prereg-Verweis. Export nach Python via `knob_registry_json()` (`lib.rs`,
//! Muster `engine_config_json`); Markdown-Doku via
//! `tools/generate_knob_docs.py` (parst diese Datei direkt, siehe dort).
//!
//! MINIMAL-INVASIV: die bestehenden `OnceLock`-Getter der Module bleiben
//! unangetastet -- diese Datei LIEST keine Env-Vars, sie DOKUMENTIERT sie.
//! Die Kopplung an den Code sichert der Waechter-Test unten
//! (`all_mosaic_env_vars_in_code_are_registered`): jeder im Quelltext
//! (engine/src + *.py) vorkommende `MOSAIC_*`-Name ohne Registratur-Eintrag
//! ist ein Testfehler -- kein stiller Knopf-Wildwuchs mehr. Die Gegenrichtung
//! (`registered_non_dead_knobs_exist_in_code`) verhindert veraltete
//! Eintraege: ein nicht-toter Eintrag, dessen Name nirgends mehr im Code
//! steht, ist ebenfalls ein Testfehler.
//!
//! FORMAT-VERTRAG mit `tools/generate_knob_docs.py`: jeder Eintrag steht als
//! EINE Zeile `KnobEntry { name: "...", default: "...", status:
//! KnobStatus::..., purpose: "...", prereg: "..." },` in [`KNOBS`] -- der
//! Generator parst genau dieses Muster. Mehrzeilige Eintraege brechen ihn.

/// Status eines Knopfs -- drei Werte aus dem Auftrag plus `Geplant`:
/// - `Aktiv`: verdrahteter Laufzeit-Hebel (Default kann an ODER aus sein).
/// - `Diagnose`: Mess-/Untersuchungs-Knopf, Default AUS, NIE im Gating.
/// - `Tot`: wirkungslos (Warn-Stub) oder entfernt -- nur noch dokumentiert.
/// - `Geplant`: in einem Prereg beschrieben, im Arbeitsbaum (noch) NICHT
///   verdrahtet -- Grep findet den Namen nur in evaluations/, nicht im Code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnobStatus {
    Aktiv,
    Diagnose,
    Tot,
    Geplant,
}

impl KnobStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            KnobStatus::Aktiv => "aktiv",
            KnobStatus::Diagnose => "diagnose",
            KnobStatus::Tot => "tot",
            KnobStatus::Geplant => "geplant",
        }
    }
}

/// Ein Registratur-Eintrag. `default` ist ein BESCHREIBENDER String (der
/// echte Default lebt im jeweiligen Getter -- Pruefstelle in `purpose`),
/// `prereg` der Beleg-Verweis oder `"-"`, wenn es keinen gibt.
#[derive(Debug, Clone, Copy)]
pub struct KnobEntry {
    pub name: &'static str,
    pub default: &'static str,
    pub status: KnobStatus,
    pub purpose: &'static str,
    pub prereg: &'static str,
}

/// Die Registratur. Gruppiert nach Themenblock, innerhalb grob nach Datei.
/// Pruefstellen (`datei:zeile`) sind der Stand 2026-08-15 und driften mit
/// Refactorings -- der Dateiname ist der stabile Teil.
#[rustfmt::skip]
pub const KNOBS: &[KnobEntry] = &[
    // ── Suche / Blattwert (net_mcts.rs) ─────────────────────────────────────
    KnobEntry { name: "MOSAIC_POINTS_UTILITY_W", default: "0.0", status: KnobStatus::Aktiv, purpose: "Utility-Blend-Gewicht w des Punkte-Kopfs; danach per GUI-Regler set_aggression_params setzbar (net_mcts.rs:158)", prereg: "PREREG_task28_aggression.md" },
    KnobEntry { name: "MOSAIC_AGGR_LAMBDA", default: "0.0", status: KnobStatus::Aktiv, purpose: "Denial-Gewicht lambda (Gegner-Punkte-Abzug im Utility-Blend); GUI-Regler wie oben (net_mcts.rs:164)", prereg: "PREREG_task28_aggression.md" },
    KnobEntry { name: "MOSAIC_VALUE_CAL_A", default: "0.0", status: KnobStatus::Aktiv, purpose: "Logit-Shift A der monotonen Value-Kalibrierung (net_mcts.rs:321)", prereg: "STATUS.md Task #30" },
    KnobEntry { name: "MOSAIC_VALUE_CAL_B", default: "1.0", status: KnobStatus::Aktiv, purpose: "Logit-Streckung B der Value-Kalibrierung (net_mcts.rs:327)", prereg: "STATUS.md Task #30" },
    KnobEntry { name: "MOSAIC_GUMBEL_C_SCALE", default: "1.0", status: KnobStatus::Aktiv, purpose: "Gewicht des sigma(q)-Terms gegen ln(prior) in der Gumbel-Wurzelauswahl -- war bis 2026-09-01 die Konstante GUMBEL_C_SCALE (net_mcts.rs)", prereg: "PREREG_prior_blind_spot.md par.G3" },
    KnobEntry { name: "MOSAIC_ROOT_CHILD_Q", default: "an (=0 schaltet ab)", status: KnobStatus::Aktiv, purpose: "Wurzelkind-Q-Logging ins Self-Play-JSON (net_mcts.rs:219)", prereg: "STATUS.md Task #35" },
    KnobEntry { name: "MOSAIC_FLOOR_SHAPING_W", default: "0.3", status: KnobStatus::Aktiv, purpose: "Gewicht der Floor-Straf-Korrektur am Netz-Blattwert (net_mcts.rs:405)", prereg: "PREREG_search_path_remeasurements.md M1" },
    KnobEntry { name: "MOSAIC_FLOOR_SHAPING_OPP_BIAS", default: "1.0", status: KnobStatus::Aktiv, purpose: "Gegner-Gewichtung des Floor-Shapings, >1 belohnt Zuschieben (net_mcts.rs:422)", prereg: "PREREG_aggression_style_measurement.md E2" },
    KnobEntry { name: "MOSAIC_NUM_DETERMINIZATIONS", default: "1", status: KnobStatus::Aktiv, purpose: "ISMCTS-Weltenzahl k, auf >=1 geklemmt (net_mcts.rs:734); je Welt wird seit 2026-09-10 nur der fuer den Wurzelspieler UNBEKANNTE Teil des Kuppelstapels neu gezogen, der eigene Rueckgabe-Block bleibt stehen (state.rs::determinize_dome_pool)", prereg: "PREREG_ismcts_determinizations.md" },
    KnobEntry { name: "MOSAIC_REACH_TARGET_K1", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-21: Lesestelle (reach_target.py) samt conjunction_head und den Cache-Schluessel-Zweigen im Rueckbau Schritt 10 entfernt; der Ownership-Kopf ist seit K7 (2026-11-30) weg, der Knopf wirkte nur unter conjunction_head=True. Ein gesetzter Wert wird still ignoriert; das Manifestfeld policy_carriers.reach_target_k1 entfaellt", prereg: "-" },
    KnobEntry { name: "MOSAIC_GUMBEL_TOP_M", default: "0 (= Formel sims/16)", status: KnobStatus::Aktiv, purpose: "fester Wurzelbreiten-Override m fuer Gumbel-Top-m (net_mcts.rs:2514)", prereg: "PREREG_search_path_remeasurements.md M2" },
    KnobEntry { name: "MOSAIC_EARLY_STOP_OBSERVE", default: "ungesetzt (= aus)", status: KnobStatus::Diagnose, purpose: "Beobachtungsmodus zum fruehen Suchende: Zieldatei fuer JSON-Zeilen je Pruefpunkt der Gumbel-Wurzelsuche. Die Suche laeuft voll, Zugfolge und Zufallszahlen bleiben gleich, ein Spec-Feld early_stop wirkt dann nicht (net_mcts/early_stop.rs observe_path)", prereg: "PREREG_adaptive_sims.md par.7" },
    KnobEntry { name: "MOSAIC_TAU_ARGMAX_FROM_MOVE", default: "0 (= aus)", status: KnobStatus::Aktiv, purpose: "Self-Play: ab Halbzug N argmax statt Besuchs-Sampling (net_mcts.rs:2540)", prereg: "PREREG_search_path_remeasurements.md M3" },
    KnobEntry { name: "MOSAIC_TAU_TIEBREAK_Q", default: "0 (Bestand: argmax der Besuche, Gleichstand = erster Eintrag)", status: KnobStatus::Diagnose, purpose: "Stichentscheid der GESPIELTEN Aktion im tau-Zweig der Self-Play-Zugwahl (self_play.rs net_drafting_policy_with_own_gap, ab MOSAIC_TAU_ARGMAX_FROM_MOVE bzw. im Ausflug): 0 = Bestand byte-gleich (argmax_index); 2 = hoechstes Q unter den Halving-Ueberlebenden (visits > 0 und >= n_min, net_mcts.rs RootOwnStats; Gleichstand mehr Besuche, dann frueherer Eintrag), ohne Ueberlebende Rueckfall auf Besuche, dann Q (visits_then_q_index); 3 = originale Gumbel-Regel, Spitze der letzten Halbierung (Rauschen der Wurzel + ln Prior + sigma(Q), Node::halving_best; PREREG_selfplay_move_rule.md par.7). Modus 1 ist seit Rueckbau Schritt 8 entfernt. Policy-Ziel, root_q und root_child_q bleiben unberuehrt, kein RNG-Zug. Der Arena-Pfad (net_search_drafting_action) betritt den tau-Zweig nie, dort wirkungslos. Ungueltig -> 0 plus einmalige Warnung (net_mcts.rs read_tau_tiebreak_q_env). Spec-Feld je Seite tau_tiebreak_q (OPTIONAL, fehlt es, gilt dieser Env-Wert; 0/2/3, sonst harter Fehler); im Lauf-Manifest (lib.rs engine_config_json)", prereg: "PREREG_asymmetric_selfplay.md par.5e1" },
    KnobEntry { name: "MOSAIC_DOME_DICE_PLACE_EPS", default: "0 (Bestand: Platz der Suche)", status: KnobStatus::Diagnose, purpose: "Klasse W, Platzwahl mit eps-Spielraum (par.5d3 Punkt 1): nach der Platzsuche der Wuerfel-Seite (MOSAIC_DOME_DICE_SIMS) werden die besuchten Plaetze mit Q >= Q_best - eps bestimmt (self_play.rs place_eps_candidates, Statistik aus net_drafting_policy_with_stats) und einer gleichverteilt aus dem Wuerfelstrom gezogen (hinter dem Wurf, kein Partie- oder Such-RNG). Policy-Ziel des Platzwahl-Records bleibt die Suche; Record-Feld dice_place_eps_pick = Zahl der Kandidaten. 0 = kein Zug, kein Feld, byte-gleich. Zahl in [0, 1], ungueltig -> 0 mit Warnung. self_play.py --dome-dice-place-eps; engine_config dome_dice_place_eps", prereg: "PREREG_asymmetric_selfplay.md par.5d3" },
    KnobEntry { name: "MOSAIC_DOME_DICE_PRIOR_TEMP", default: "0 (Bestand: Quelle gleichverteilt)", status: KnobStatus::Diagnose, purpose: "Klasse W, Quellenregel prior_tempered (par.5d3 Punkt 2): bei T > 0 zieht der Wuerfel unter den belegten Auslageplaetzen und der obersten Stapelplatte nach softmax(ln prior / T), Prior je Option = Summe der Netz-Priors ihrer Plattenaktionen (self_play.rs tempered_source_weights). Echte Partie: EIN Forward-Pass ohne Masse-Cutoff (net_mcts.rs dome_plate_priors); Zufallsknoten im Baum: die dice_members des Elternknotens (net_mcts.rs dice_chance_choice). Rotation weiter gleichverteilt. engine_config dome_dice_source_rule = prior_tempered_over_display_slots_and_stack_top. 0 = gleichverteilt, byte-gleich. Zahl in [0, 1000], ungueltig -> 0 mit Warnung. self_play.py --dome-dice-prior-temp; engine_config dome_dice_prior_temp", prereg: "PREREG_asymmetric_selfplay.md par.5d3" },
    KnobEntry { name: "MOSAIC_IMPLICIT_MINIMAX_A", default: "0.0 (aus)", status: KnobStatus::Aktiv, purpose: "Mischgewicht alpha der Implicit-Minimax-Backups (Baier/Winands): Selektions-Q der Tiefe-≥1-Gumbel-Auswahl wird (1-alpha)*Q_MC + alpha*v_IM, v_IM per Minimax ueber besuchte Kinder rueckpropagiert. Welle-1-Pilot der Agenten-Kapselung (PREREG_agent_encapsulation.md): liest ueber SearchConfig::from_env() (net_mcts.rs) statt eines prozessglobalen OnceLock -- der Knopf bleibt die Default-Quelle, pro-Seite ueberschreibbar per Spec-Datei (models/<name>.spec.json) an net_arena_match/net_vs_net_arena_match/net_self_play_games", prereg: "PREREG_implicit_minimax_backup.md par.1; PREREG_agent_encapsulation.md par.4" },
    KnobEntry { name: "MOSAIC_LONG_ROW_INIT_W", default: "0.0 (aus)", status: KnobStatus::Aktiv, purpose: "Gewicht des Langreihen-INITIIERUNGS-Additivs am Netz-Blattwert: (begonnene lange Reihen ego - begonnene lange Reihen gegner) / LONG_ROW_INIT_SHAPING_SCALE, tanh-gesaettigt, additiv wie das Floor-Shaping. Stufenfunktion am Uebergang 0->1 in Musterreihe 5/6, KEIN Fuellstands-Anteil -- PREREG_long_row_payoff.md par.2a hat gemessen, dass die Luecke zum Heuristik-Lehrer im BEGINNEN sitzt (Policy-Masse 11,5 % gegen 25,2 %, Faktor ~3, flach ueber R1-4), nicht im Fortsetzen. Nenner 10 statt 50, damit der maximale Blattwert-Shift (0,059 bei w=0,3) dem Floor-Term entspricht statt fuenfmal schwaecher zu sein (PREREG_floor_shaping_scale.md). Liest ueber SearchConfig, pro Seite per Spec-Datei ueberschreibbar", prereg: "PREREG_long_row_payoff.md par.3/B1; PREREG_floor_shaping_scale.md par.2" },
    KnobEntry { name: "MOSAIC_SCORE_UTILITY_C", default: "0.0 (aus)", status: KnobStatus::Aktiv, purpose: "K1 fuer v24: Gewicht c der saettigenden, RE-ZENTRIERTEN Margen-Utility am Netz-Blattwert, u = c*(2/pi)*atan((x - x0)/b), x = Punktemarge des Blatts aus Punkte- und Gegnerpunkte-Kopf (50*atanh je Kopf, Punkteeinheiten), x0 dieselbe Marge an der Wurzel (einmal je Suche, ueber SearchConfig ans Blatt gereicht, kein prozessweiter Cache). U = clamp(wr + u, 0, 1) (K1-A, Klammerung als Messvariante; Klammer-Anteil per score_utility_stats()). Nur netzbewertete Blaetter (net_mcts.rs apply_score_utility), Round-5-Anker und Task-#28-Blend unberuehrt. Liest ueber SearchConfig::from_env, pro Seite per Spec-Datei ueberschreibbar (Pflichtfeld score_utility_c)", prereg: "PREREG_saturating_score_utility.md par.14; PREREG_v24_window.md par.8" },
    KnobEntry { name: "MOSAIC_SCORE_UTILITY_B", default: "20", status: KnobStatus::Aktiv, purpose: "Breite b (Punkte) der Saettigung im K1-Term (siehe MOSAIC_SCORE_UTILITY_C); Referenzsetzung 20 = Marge, die der Plattenblick allein zwischen sonst gleich starken Spielern erzeugt (Nutzer-Entscheid 2026-09-03, par.14.5), aus dem Spielverstaendnis wie VALUE_SCALE/MARGIN_SCALE, nicht aus einer Netzverteilung. Breitenprobe b = 10 als Folgearm. Nur wirksam bei c != 0; Spec-Pflichtfeld score_utility_b", prereg: "PREREG_saturating_score_utility.md par.14.1/14.5" },
    KnobEntry { name: "MOSAIC_ENVELOPE_SEARCH_C", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: der Such- und Tiling-Term der geometrischen Einhuellenden (Huelle) ist samt allen Knoepfen aus der Engine entfernt (Nutzer-Entscheid, PREREG_entity_g4_experiment_plan.md par.12u). Ein gesetzter Wert wird still ignoriert. Spec-Felder der Huelle nimmt der Spec-Leser weiter an, solange die drei Gewichte 0 sind (net_mcts/removed_envelope_fields.rs)", prereg: "PREREG_entity_g4_experiment_plan.md par.12u" },
    KnobEntry { name: "MOSAIC_ENVELOPE_TILING_W", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: der Such- und Tiling-Term der geometrischen Einhuellenden (Huelle) ist samt allen Knoepfen aus der Engine entfernt (Nutzer-Entscheid, PREREG_entity_g4_experiment_plan.md par.12u). Ein gesetzter Wert wird still ignoriert. Spec-Felder der Huelle nimmt der Spec-Leser weiter an, solange die drei Gewichte 0 sind (net_mcts/removed_envelope_fields.rs)", prereg: "PREREG_entity_g4_experiment_plan.md par.12u" },
    KnobEntry { name: "MOSAIC_ENVELOPE_PROFILE", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: der Such- und Tiling-Term der geometrischen Einhuellenden (Huelle) ist samt allen Knoepfen aus der Engine entfernt (Nutzer-Entscheid, PREREG_entity_g4_experiment_plan.md par.12u). Ein gesetzter Wert wird still ignoriert. Spec-Felder der Huelle nimmt der Spec-Leser weiter an, solange die drei Gewichte 0 sind (net_mcts/removed_envelope_fields.rs)", prereg: "PREREG_entity_g4_experiment_plan.md par.12u" },
    KnobEntry { name: "MOSAIC_ENVELOPE_TILING_VALUE_W", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: der Such- und Tiling-Term der geometrischen Einhuellenden (Huelle) ist samt allen Knoepfen aus der Engine entfernt (Nutzer-Entscheid, PREREG_entity_g4_experiment_plan.md par.12u). Ein gesetzter Wert wird still ignoriert. Spec-Felder der Huelle nimmt der Spec-Leser weiter an, solange die drei Gewichte 0 sind (net_mcts/removed_envelope_fields.rs)", prereg: "PREREG_entity_g4_experiment_plan.md par.12u" },
    KnobEntry { name: "MOSAIC_ENVELOPE_PROJECTED", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: der Such- und Tiling-Term der geometrischen Einhuellenden (Huelle) ist samt allen Knoepfen aus der Engine entfernt (Nutzer-Entscheid, PREREG_entity_g4_experiment_plan.md par.12u). Ein gesetzter Wert wird still ignoriert. Spec-Felder der Huelle nimmt der Spec-Leser weiter an, solange die drei Gewichte 0 sind (net_mcts/removed_envelope_fields.rs)", prereg: "PREREG_entity_g4_experiment_plan.md par.12u" },
    KnobEntry { name: "MOSAIC_ENVELOPE_REACH_W", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: der Such- und Tiling-Term der geometrischen Einhuellenden (Huelle) ist samt allen Knoepfen aus der Engine entfernt (Nutzer-Entscheid, PREREG_entity_g4_experiment_plan.md par.12u). Ein gesetzter Wert wird still ignoriert. Spec-Felder der Huelle nimmt der Spec-Leser weiter an, solange die drei Gewichte 0 sind (net_mcts/removed_envelope_fields.rs)", prereg: "PREREG_entity_g4_experiment_plan.md par.12u" },
    KnobEntry { name: "MOSAIC_ENVELOPE_SLOT_W", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: der Such- und Tiling-Term der geometrischen Einhuellenden (Huelle) ist samt allen Knoepfen aus der Engine entfernt (Nutzer-Entscheid, PREREG_entity_g4_experiment_plan.md par.12u). Ein gesetzter Wert wird still ignoriert. Spec-Felder der Huelle nimmt der Spec-Leser weiter an, solange die drei Gewichte 0 sind (net_mcts/removed_envelope_fields.rs)", prereg: "PREREG_entity_g4_experiment_plan.md par.12u" },
    KnobEntry { name: "MOSAIC_ENVELOPE_FLUSH_W", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: der Such- und Tiling-Term der geometrischen Einhuellenden (Huelle) ist samt allen Knoepfen aus der Engine entfernt (Nutzer-Entscheid, PREREG_entity_g4_experiment_plan.md par.12u). Ein gesetzter Wert wird still ignoriert. Spec-Felder der Huelle nimmt der Spec-Leser weiter an, solange die drei Gewichte 0 sind (net_mcts/removed_envelope_fields.rs)", prereg: "PREREG_entity_g4_experiment_plan.md par.12u" },
    KnobEntry { name: "MOSAIC_ENVELOPE_HULL_FORM", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: der Such- und Tiling-Term der geometrischen Einhuellenden (Huelle) ist samt allen Knoepfen aus der Engine entfernt (Nutzer-Entscheid, PREREG_entity_g4_experiment_plan.md par.12u). Ein gesetzter Wert wird still ignoriert. Spec-Felder der Huelle nimmt der Spec-Leser weiter an, solange die drei Gewichte 0 sind (net_mcts/removed_envelope_fields.rs)", prereg: "PREREG_entity_g4_experiment_plan.md par.12u" },
    KnobEntry { name: "MOSAIC_SPECIAL_ROW6_W", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: der Such- und Tiling-Term der geometrischen Einhuellenden (Huelle) ist samt allen Knoepfen aus der Engine entfernt (Nutzer-Entscheid, PREREG_entity_g4_experiment_plan.md par.12u). Ein gesetzter Wert wird still ignoriert. Spec-Felder der Huelle nimmt der Spec-Leser weiter an, solange die drei Gewichte 0 sind (net_mcts/removed_envelope_fields.rs)", prereg: "PREREG_entity_g4_experiment_plan.md par.12u" },
    KnobEntry { name: "MOSAIC_DEAD_CELL_W", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: der Such- und Tiling-Term der geometrischen Einhuellenden (Huelle) ist samt allen Knoepfen aus der Engine entfernt (Nutzer-Entscheid, PREREG_entity_g4_experiment_plan.md par.12u). Ein gesetzter Wert wird still ignoriert. Spec-Felder der Huelle nimmt der Spec-Leser weiter an, solange die drei Gewichte 0 sind (net_mcts/removed_envelope_fields.rs)", prereg: "PREREG_entity_g4_experiment_plan.md par.12u" },
    KnobEntry { name: "MOSAIC_OUT_WILD_W", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: der Such- und Tiling-Term der geometrischen Einhuellenden (Huelle) ist samt allen Knoepfen aus der Engine entfernt (Nutzer-Entscheid, PREREG_entity_g4_experiment_plan.md par.12u). Ein gesetzter Wert wird still ignoriert. Spec-Felder der Huelle nimmt der Spec-Leser weiter an, solange die drei Gewichte 0 sind (net_mcts/removed_envelope_fields.rs)", prereg: "PREREG_entity_g4_experiment_plan.md par.12u" },
    KnobEntry { name: "MOSAIC_ROUND_EST_C", default: "0.0 (aus)", status: KnobStatus::Diagnose, purpose: "K4 par.3 'Rundenschaetzer am Blattwert' (eingetaktet 2026-09-11 als v28-Schritt 7, gebaut 2026-09-12): Gewicht C_est des additiven Terms shift = C_est * tanh((E(0) - E(1)) / B_est(Runde)) am Netz-Blattwert, mit E(pi) = solve_round_final_score(state, pi) - score(pi) + projected_unplaceable_penalty(pi) in PUNKTEN (Vorzeichen wie mcts.rs player_total; scoring_progress geht NICHT ein). Nullsumme, beide Seiten auf [0,1] geklammert, Stelle im Blatt-Pfad direkt hinter dem K3-Term (net_mcts.rs round_estimate_shift_state). In Runde 5 immer 0 (dort rechnet der exakte Loeser samt Endwertung, gleiche Auflage wie beim K3-Profil). 0 = aus, bitidentisch: der Zweig wird gar nicht betreten, also auch kein Solveraufruf. Kosten sonst: der Solver ist thread-lokal memoisiert (MOSAIC_TILING_CACHE, Default an) und der Feature-Bau desselben Blattes hat den Schluessel fuer beide Spieler schon gefuellt, es bleibt ein HashMap-Treffer. Spec-Feld je Seite (round_est_c), OPTIONAL mit Default 0, damit die eingefrorenen Artefakte weiter laden; dieser Env-Wert ist der Default von SearchConfig::from_env", prereg: "PREREG_round_estimate_leaf_term.md par.3/par.6a" },
    KnobEntry { name: "MOSAIC_ROUND_EST_B_PROFILE", default: "3,8,10,12 (P90 je Runde 1..4)", status: KnobStatus::Diagnose, purpose: "K4-Skala B_est(Runde 1..4) in Punkten, vier Kommazahlen > 0 -- Nenner im tanh des Rundenschaetzer-Terms (siehe MOSAIC_ROUND_EST_C). Default ist par.4 Variante (a): die gemessenen P90-Betraege von E(0) - E(1) je Runde aus round_estimate_scale_probe.json (2026-09-05, 38.073 Draft-Zustaende R1-R4), 3 / 8 / 10 / 12. Grund fuer ein PROFIL statt einer Skala: die Differenz waechst ueber die Runden um Faktor 4, eine einzelne Skala 9,25 liesse den Term in Runde 1 praktisch aus. Runde 5 steht nicht im Profil, dort ist der Term per Auflage 0. Ungueltig (nicht vier Werte, nicht > 0, nicht parsbar) -> Default plus einmalige Warnung. Spec-Feld je Seite (round_est_b_profile, Feld mit 4 Zahlen), OPTIONAL; nur wirksam bei round_est_c != 0", prereg: "PREREG_round_estimate_leaf_term.md par.4/par.6a" },
    KnobEntry { name: "MOSAIC_SPECIAL_UNLOCK_W", default: "0.0 (aus)", status: KnobStatus::Diagnose, purpose: "K6 par.13.1 'Spezial-Freischaltungs-Fortschritt am Blattwert' (Nutzer 2026-09-17 'lass es bauen und takte es ein', gebaut 2026-09-17): Gewicht w des additiven Terms shift = w * (U(0) - U(1)) / 18 am Netz-Blattwert, mit U(pi) = scoring::unlock_progress_beta(player, state.scoring_tile_ids, beta) (scoring.rs:373) -- je Kuppel-Slot der reihenabhaengige Spezialbonus 1..6 (rasterreihe + 1) plus Teilkredit wert * (n_s/3)^beta fuer noch offene Slots. Nullsumme, beide Seiten auf [0,1] geklammert, Stelle im Blatt-Pfad direkt hinter dem K4-Term (net_mcts.rs special_unlock_shift_state). Die Norm 18 ist KONSTRUKTIV (halbe Maximalbelegung 36), kein gemessenes P90 -- bewusst, Lehre aus K4 par.7c. Keine Runden-Auflage (anders als K3/K4): par.13.1 nennt keine. 0 = aus, bitidentisch: der Zweig wird gar nicht betreten, also auch keine Fortschrittsrechnung. Kosten sonst gering: kein Loeser und kein Netzaufruf, unlock_progress_beta liest nur das Brett. WIRKORT NUR DER NETZ-BLATTPFAD (node_from_net_outputs): der Heuristik-Pfad (mcts.rs, Elo-Anker hv1_anchor_seg2, Rezept hv1) kennt weder SearchConfig noch diesen Term. Spec-Feld je Seite (special_unlock_w), OPTIONAL mit Default 0, damit die eingefrorenen Artefakte weiter laden; dieser Env-Wert ist der Default von SearchConfig::from_env", prereg: "PREREG_special_tile_yield.md par.13/par.13.1" },
    KnobEntry { name: "MOSAIC_SPECIAL_UNLOCK_BETA", default: "2.0", status: KnobStatus::Diagnose, purpose: "K6-Exponent beta des Teilkredits wert_s * (n_s/3)^beta in scoring::unlock_progress_beta (siehe MOSAIC_SPECIAL_UNLOCK_W). Default 2,0 = der Buendelungs-Exponent der Progress-Familie (shaping.rs UNLOCK_SHAPING_BETA); beta > 1 macht den letzten Schritt zur Freischaltung teurer als den ersten, beta = 1 ist linear. Ungueltig (nicht parsbar, nicht endlich, negativ) -> 2,0 plus einmalige Warnung; negativ ist gesperrt, weil 0^beta bei leerem Slot sonst +inf waere. Spec-Feld je Seite (special_unlock_beta), OPTIONAL mit Default 2,0; nur wirksam bei special_unlock_w != 0", prereg: "PREREG_special_tile_yield.md par.13.1" },
    KnobEntry { name: "MOSAIC_RETURN_ORDER_MODE", default: "0 (Ziehreihenfolge)", status: KnobStatus::Diagnose, purpose: "Rueckgabe-Reihenfolge der nicht gewaehlten Kuppelplatten (Nutzer 2026-09-12: 'das ist ein gueltiger Zug und dadurch laesst sich beeinflussen wann welche kuppelplatte kommt'): 0 = Bestand, kanonisch die Ziehreihenfolge (bitidentisch, kein Klon, kein Vorwaertspass, keine Zufallszahl); 1 = netzbewertet -- je Permutation der Restplatten (Kopf, hoechstens 3! = 6, self_play.rs return_order_candidates) der Folgezustand auf einem Klon ueber dieselben zwei apply_drafting-Stufen wie der echte Zug, bewertet mit net_mcts.rs net_leaf_eval, Eintrag des RUECKLEGERS (Perspektive wie deviation_best_action; net_tiling_tiebreak_value passt NICHT, dessen debug_assert auf current_player == pi waere verletzt, weil der Stapelzug den Spieler wechselt), Gleichstand -> Ziehreihenfolge; 2 = Handregel ohne Netz, absteigend nach self_play.rs return_order_tile_score (Spezialfeld 2, Jokerfeld 1, Normalfeld 1 bei gebundener Musterreihe derselben Farbe), stabil sortiert. OBEN ist Position 0 von return_order: gezogen wird per dome_tile_pool.remove(0) (game.rs:187), zurueckgelegt per push ans Ende (game.rs:290) -- innerhalb des Blocks kommt return_order[0] zuerst wieder. Wirkort ist das ENDE der Ziehserie (self_play.rs resolve_and_apply_stack_draw_with) und der GUI-Default (py.rs apply_dome_stack_choose); der Suchbaum (game.rs:413 generate_draw_stack_moves) bleibt bei einem Kandidaten je (Platte, Slot). Verdrahtet in unified_game_loop (beide Netz-Arenen und der Netz-Self-Play, je Seite), referee.rs drafting_decide_and_apply_inprocess und py.rs ai_drafting_net_step; NICHT im Worker-Pfad des Referees (kein Netz im Prozess) und nicht in den Heuristik-Seiten (hv1 bleibt bei 0, par.4). Abweichungen stehen als [return_order]-Zeile im Spiel-Log (par.5 Diagnostik). SEIT 2026-09-18 (R3, PREREG par.12.7/par.12.9) gilt der Modus nur noch fuer Seiten OHNE das Knoten-Tor: bei einem Netz mit mindestens NUM_ACTIONS=414 Policy-Ausgaengen oeffnet apply_drafting zwischen ChooseDrawStackSlot und ChooseDomeRotation den Knoten (Action::ChooseReturnFirst, IDs 411..413), und die SCHLEIFE entscheidet ihn mit eigener Suche und Besuchsverteilung als Lernziel (Nutzer-Entscheid 'dann a'); der Aufloeser laeuft fuer solche Seiten nicht mehr, dieser Modus also auch nicht. Unter MOSAIC_STACK_DRAW_RESEARCH=1 laeuft er fuer keine Seite. SEIT 2026-09-25 hat auch die Netz-KI der GUI das Knoten-Tor (py.rs ai_drafting_net_step, PREREG_dome_return_order.md par.14); dort gilt der Modus nur noch fuer 406er-Netze und als Default beim Stapelzug des MENSCHEN (py.rs apply_dome_stack_choose). Spec-Feld je Seite (return_order_mode), OPTIONAL mit Default 0, damit die eingefrorenen Artefakte weiter laden; dieser Env-Wert ist der Default von SearchConfig::from_env", prereg: "PREREG_dome_return_order.md par.4/par.5" },
    KnobEntry { name: "MOSAIC_RETURN_ORDER_RANDOM_P", default: "0.0 (= aus)", status: KnobStatus::Diagnose, purpose: "ERZEUGUNGS-Knopf der Rueckgabe-Streuung (Nutzer 2026-09-14: 'ich wuerd bewusst im self play spiele generieren mit stapelzug > 5 und dort dann zufaellig zuruecklegen lassen. dann hat der value head bzw. die policy was zum lernen'): Wahrscheinlichkeit JE RUECKGABE mit mindestens DREI Restplatten (RETURN_ORDER_MIN_REST, par.11b Punkt 1: bei zwei gibt es nichts zu gestalten) UND NUR IN DEN RUNDEN 1 BIS 4 (self_play.rs::return_order_round_allowed; in Runde NUM_ROUNDS folgt die Endwertung, eine zurueckgelegte Platte kommt nie wieder an die Reihe -- dort wird weder gestreut noch gezogen noch markiert), dass die Reihenfolge der zurueckgelegten Kuppelplatten gleichverteilt gemischt wird statt vom Entscheider (MOSAIC_RETURN_ORDER_MODE) zu kommen. Die Muenze faellt JE RUECKGABE, nicht je Partie: par.11b Punkt 2/3 (Muenze je Partie plus Reservoir) ist in par.11c VERWORFEN, weil die Streuung sofort auf den Stapel wirkt und ein Reservoir seinen Gewinner nachtraeglich nicht mehr verdraengen kann (Begruendung an return_order_round_allowed). Die effektive Partie-Rate ist darum hoeher als p, und die Dosis ist darauf geeicht. Zweck ist NICHT ein besserer Entscheid, sondern VARIANZ im Korpus -- ohne sie kann kein A/B die Wirkung der Reihenfolge zeigen (Henne-Ei, par.10). KEIN Permutations-Deckel: RETURN_ORDER_MAX_PERMUTED = 3 existiert nur wegen der n!-Aufzaehlung des Modus 1, eine EINZELNE Zufallspermutation zaehlt nichts auf -- gemischt wird der ganze Rest, auch bei langen Ziehserien (MAX_STACK_PEEKS = 20). Wirkt NUR im aufzeichnenden Self-Play (self_play.rs unified_game_loop, recording-Zweig); Arena, Gating, Referee und py.rs geben None und bleiben Bestand. Der Zufall kommt NICHT aus dem Partie-RNG, sondern aus derive_search_seed(game_seed ^ RETURN_ORDER_SEED_DISTINGUISHER, move_number) (PREREG_search_rng_split-Muster) -- die Partie bleibt seed-reproduzierbar und ihr Zufallsstrom verschiebt sich auch bei p > 0 nicht. Der Record traegt return_order_randomized=true, sobald die MUENZE gefallen ist (nicht erst bei abweichender Permutation); policy_target_valid bleibt ANDERS ALS bei der Startkuppel UNBERUEHRT, weil nicht die Aktion zufaellig ist, sondern nur ein Nebenaspekt derselben Aktion -- die Reihenfolge hat keine Policy-Dimension (par.2). Bei 0.0 wird KEINE Zufallszahl gezogen und kein Feld geschrieben (bitidentisch, self_play.rs::sample_random_return_order). Ausserhalb [0,1] -> Default mit einmaliger Warnung. Kein Spec-Feld -- reiner Erzeugungsknopf, steht im Lauf-Manifest (engine_config return_order_random_p). REICHWEITE: vom 2026-09-18 (par.12.9) bis zum 2026-09-19 sass die Streuung allein im Aufloeser und war fuer Seiten mit aktivem Knoten-Tor wirkungslos (gemessen in PREREG_v30_window.md par.9). SEIT 2026-09-19 sitzt sie AUCH im Knoten-Weg (self_play.rs unified_game_loop, Block 'Rueckgabe-Streuung im KNOTEN-Weg'), also dort, wo die Rueckgabe heute entschieden wird. Belegt an der v32-Erzeugung: 28 von 200 Sockel-Partien gestreut = 14,0 Prozent bei p = 0,81 (PREREG_dome_return_order.md par.13). Berichtigt 2026-09-25; bis dahin stand hier, der Knopf erreiche solche Seiten nicht", prereg: "PREREG_dome_return_order.md par.11/par.11a/par.11b" },
    KnobEntry { name: "MOSAIC_START_BY_SEARCH", default: "0 (Handregel)", status: KnobStatus::Diagnose, purpose: "Startsetzung der Kuppelplatte als SUCHENTSCHEID statt als Handregel (Nutzer 2026-09-12: 'im arena spiel wuerd ich die entscheidung der einhuellenden bzw. der suche ueberlassen. aehnlich wie die kuppelplatten bereits heute selektiert und gelegt werden'): 0 = Bestand, self_play.rs choose_start_placement (Farbzaehler der Sonnenfelder plus Eckbonus, Spezialfelder mit 0,0 bewertet) -- bitidentisch, kein Netzaufruf, keine Zufallszahl, kein zusaetzliches Record-Feld. 1 = net_mcts.rs search_start_placement: Wurzel ist die Startsetzung des Spielers, Kinder sind die legalen Start-Aktionen aus start_placement_kandidaten (bis zu 3 Platten x 9 Slots x 4 Rotationen = 108), Prior aus dem Policy-Kopf ueber die zweistufige Kuppel-Kodierung (Slot-IDs 328..354, Rotation 391..394 -- der Record-Schluessel type=dome fiel bis zum 2026-09-12 in action_to_id auf den Fallback 405 und trennte die Kandidaten NICHT; seit dem Waechter dort hat er einen expliziten Zweig mit derselben ID-Bildung wie choose_dome_slot), Auslese per Gumbel-Top-m und Sequential Halving wie an jeder anderen Wurzel, Blatt = gewoehnlicher Netzwert samt Einhuellenden-Verschiebung (make_node). Kosten: EIN Vorwaertspass fuer die Priors plus sims Simulationen, also rund ein Drafting-Zug je Partie und Seite. Gilt NUR, wo ein NETZ zieht: verdrahtet in unified_game_loop (Netz-Self-Play und beide Netz-Arenen, je Seite), referee.rs advance_to_decision (in-process, mit spec_p0/spec_p1) und choose_start_placement_json (Worker) sowie py.rs ai_start_tile_json (GUI). Heuristik-Seiten (hv1/hv2, der eingefrorene Elo-Anker) behalten die Handregel auch bei 1 -- ein Anker, der sich bewegt, ist keiner. NICHT verdrahtet: round_transition.rs (Rundenuebergangs-Simulation) und die netzfreien Diagnose-Schleifen. Im Self-Play traegt der Start-Record dann start_by_search=true, policy_target_valid=true und als Policy-Ziel die Besuchsverteilung statt des One-Hot (corpus_dataset.py gibt genau diesen Records Policy-Gewicht 1). MOSAIC_START_SLOT_P0/P1 und MOSAIC_START_SLOT_RANDOM_P haben VORRANG: zieht die Streuung, bleibt es bei Handregel-im-Slot und policy_target_valid=false. Ungueltiger Wert -> 0 plus einmalige Warnung. Spec-Feld je Seite (start_by_search), OPTIONAL mit Default 0, damit die eingefrorenen Artefakte weiter laden; dieser Env-Wert ist der Default von SearchConfig::from_env", prereg: "PREREG_start_dome_choice.md par.9c" },
    KnobEntry { name: "MOSAIC_SINGLE_PASS_OTHER_VAL", default: "0 (aus = zwei Vorwaertspaesse, Bestand)", status: KnobStatus::Diagnose, purpose: "E1, Einpass-Konsum des Netz-Blattwerts (PREREG_evaluator_pretests.md par.5a; ersetzt die Kompilierzeit-Konstante MIRROR_OTHER_VAL, deren Name nur noch als Alias des Defaults fuer lib.rs engine_config_json steht). 0 = Bestand, bitidentisch: je Netz-Blatt zwei Vorwaertspaesse als EIN Batch-2-Aufruf (Mover plus geflippter current_player), other_val aus dem zweiten, Perspektiven-Divergenz wird gezaehlt. 1 = EIN Vorwaertspass, other_val = 1 - mover_val, kein Batch-2-Aufruf, keine Divergenz-Zaehlung (waere per Konstruktion 0). Wirkorte der Suche ueber das Seiten-Feld SearchConfig single_pass_other_val: net_mcts.rs make_node (auch Hybrid-Pfad), batched_expand_root_candidates, node_from_net_outputs und das Variante-B-Blatt (net_leaf_eval_with). Die SearchConfig-freien Label-Pfade (net_mcts.rs net_leaf_eval, gerufen aus round_transition_deep.rs und self_play.rs: TD-Bootstrap, Rueckgabe-Bewertung) lesen diesen Env-Wert direkt (OnceLock) -- mit Knopf aendern sich darum auch die Bootstrap-Werte der Erzeugung, gewollt laut par.5b. Vortest par.8a: Einpass gegen Ausgang so genau wie der geflippte Pass (B_e1 - B_flip = -0,00012, n = 48.799 Zustaende R1-4); der zweite Pass ist im Mittel um +0,023 optimistisch (Summe der beiden Siegwahrscheinlichkeiten). Ungueltig (nicht 0 oder 1) -> 0 plus einmalige Warnung. Spec-Feld je Seite (single_pass_other_val, OPTIONAL, 0 oder 1 als Zahl; fehlt es, gilt dieser Env-Wert), Default von SearchConfig::from_env", prereg: "PREREG_evaluator_pretests.md par.5a/par.5b" },
    // ── Runde 5 (round5.rs) ─────────────────────────────────────────────────
    KnobEntry { name: "MOSAIC_R5_CHANCE_NODES", default: "an (=0 Altverhalten)", status: KnobStatus::Aktiv, purpose: "Zufallsknoten fuer verdeckte Bonuschips im R5-Loeser, scharf seit 2026-08-10 (round5.rs:159)", prereg: "PREREG_chance_nodes.md" },
    KnobEntry { name: "MOSAIC_R5_NET_SOLVER", default: "an (=0 Gegenprobe Netz)", status: KnobStatus::Aktiv, purpose: "Netzpfad nutzt in Runde 5 den exakten Loeser statt des Netz-Blattwerts (round5.rs net_solver_enabled). SEIT 2026-09-26 nur noch der ENV-DEFAULT des Seiten-Felds SearchConfig r5_net_solver (Spec-Feld r5_net_solver, OPTIONAL, 0 oder 1 als Zahl; fehlt es, gilt dieser Env-Wert): die drei Netz-Sucheinstiege (net_mcts.rs net_search_drafting_action, net_root_child_stats_and_policy, net_search_with_tree_inner) lesen das Feld ihrer Seite ueber r5_solver_takes_over, damit ein A/B Loeser gegen Netzsuche in Runde 5 mit demselben Champion fahrbar ist. 0 = das Netz sucht in Runde 5 wie in Runde 1-4. Nicht betroffen: Heuristik-Bahn (mcts.rs) und eingefrorener round5_anchor.rs, Tiling in Runde 5, TD-Bootstrap-Labels 4->5 (round5.rs exact_round5_outcome). Auswertung getrimmt: 1 = an, 0 = aus, leer = Default, jeder andere Wert = Default mit einmaliger Warnung (Code-Review 2026-10-02 #21, vorher ohne Trim und jeder Wert ausser 0 = an). Seit 2026-10-01 kann eine Seite mit 0 ueber das Spec-Feld r5_net_sims (OPTIONAL, ganze Zahl, OHNE Env-Knopf) eigene Sims fuer die Netzsuche in Runde 5 setzen (net_mcts.rs r5_adjusted_base_sims, PREREG_r5_net_vs_solver.md par.5b)", prereg: "PREREG_r5_net_vs_solver.md par.2; PREREG_chance_nodes.md Teil E" },
    KnobEntry { name: "MOSAIC_R5_NODE_BUDGET", default: "200", status: KnobStatus::Aktiv, purpose: "Knotenbudget je R5-Entscheidung (round5.rs node_budget, NODE_BUDGET round5.rs:88). Wirkt auf Heuristik-Bahn, exact_round5_outcome (4->5-Label) und als ENV-DEFAULT des Seiten-Felds SearchConfig r5_solver_node_budget (Spec-Feld r5_solver_node_budget, OPTIONAL, ganze Zahl >= 1; seit 2026-09-27, PREREG_r5_net_vs_solver.md par.5a). Getrimmt gelesen; ein ungueltiger Wert faellt mit einmaliger Warnung auf 200 zurueck (Code-Review 2026-10-02 #21, vorher still)", prereg: "PREREG_chance_nodes.md" },
    KnobEntry { name: "MOSAIC_R5_SOLVER_ITERATIVE", default: "0 (aus = Loeser ohne Vertiefung, Bestand)", status: KnobStatus::Diagnose, purpose: "Runde-5-Loeser der Netzseiten mit iterativer Vertiefung (round5.rs choose_action_iterative): d = 2, 3, ... Alpha-Beta mit statischem Blattwert an der Tiefengrenze, Wurzelkinder je Iteration nach der vorigen sortiert, ein gemeinsames Knotenbudget, Rueckgabe = bester Zug der letzten vollstaendigen Iteration; Not-Deckel max(5 s, Budget x 4,4 ms x 5). Nur ENV-DEFAULT des Seiten-Felds SearchConfig r5_solver_iterative (Spec-Feld r5_solver_iterative, OPTIONAL, 0 oder 1 als Zahl). 0 = Bestand, bitidentisch: derselbe Kern wie round5::choose_action. Wirkt nur, wo r5_net_solver an ist; Heuristik-Bahn, Anker und Label-Pfade lesen ihn nicht", prereg: "PREREG_r5_net_vs_solver.md par.5a" },
    KnobEntry { name: "MOSAIC_TREE_REUSE", default: "0 (aus = jede Suche frisch, Bestand)", status: KnobStatus::Aktiv, purpose: "Teilbaum-Wiederverwendung zwischen zwei Entscheiden DERSELBEN Seite (ENTWURF 2026-10-05, ungebaut und ungemessen). Env-Default des Seiten-Felds SearchConfig tree_reuse (Spec-Feld tree_reuse, OPTIONAL, 0 oder 1 als Zahl; fehlt es, gilt dieser Env-Wert; net_mcts.rs read_tree_reuse_env). Wirkt NUR im Arena-Agenten (self_play.rs NetArenaAgent, net_arena_choose_action_with_tree -> net_mcts.rs net_search_drafting_action_reuse): der Agent haelt den Baum seiner letzten Suche, take_reuse_start sucht darin den Knoten, der zum echten Zustand passt (verdeckte Bestaende der damaligen Welt eingesetzt, Rest per state_to_json_exact verglichen), und die Suche laeuft in DIESER Welt weiter (keine neue Wurzel-Determinisierung). Wurzel frisch: Gumbel-Top-m und Sequential Halving ueber alle Kandidaten, uebernommene Kinder mit Besuchen/Werten/Prioren, finale Wahl ueber die Halving-Ueberlebenden. Budget = nur NEUE Simulationen. Kein Reuse bei ISMCTS k > 1, Klasse W, PUCT-Pfad, Runde-5-Loeser; Runde 5 selbst steuert MOSAIC_TREE_REUSE_ROUND5 (Default an = mit Reuse). Self-Play, Referee/GUI und Record-Einstiege lesen das Feld nicht. Diagnose je Partie: Logzeile [tree_reuse] (nur bei Knopf an)", prereg: "PREREG_tree_reuse.md par.2/par.2a" },
    KnobEntry { name: "MOSAIC_TREE_REUSE_ROUND5", default: "1 (an = Runde 5 mit Reuse; wirkungslos bei MOSAIC_TREE_REUSE 0)", status: KnobStatus::Aktiv, purpose: "Teilbaum-Wiederverwendung auch in Runde 5 (ENTWURF, ungebaut und ungemessen; par.5.4 entschieden 2026-10-06). Env-Default des Seiten-Felds SearchConfig tree_reuse_round5 (Spec-Feld tree_reuse_round5, OPTIONAL, 0 oder 1 als Zahl; fehlt es, gilt dieser Env-Wert; net_mcts.rs read_tree_reuse_round5_env, TREE_REUSE_ROUND5_DEFAULT). Wirkt NUR bei tree_reuse an, in net_mcts.rs net_search_drafting_action_reuse: 1 = Runde 5 laeuft mit gehaltenem Baum wie R1-R4, 0 = Runde 5 sucht frisch und haelt nichts (Ausschluss ueber round5::applies, Stand des ersten Entwurfs). Der Runde-5-Loeser (r5_net_solver an) bleibt in beiden Faellen ohne Reuse", prereg: "PREREG_tree_reuse.md par.2/par.5.4" },
    // ── Inferenz-Backends (entfernt) ────────────────────────────────────────
    KnobEntry { name: "MOSAIC_INTERLEAVE_ENABLED", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: Verschraenkung mehrerer Suchfaeden (Weg V) samt ihrem Modul entfernt (Nutzer-Entscheid); ein gesetzter Wert wird still ignoriert", prereg: "PREREG_async_search.md" },
    KnobEntry { name: "MOSAIC_INTERLEAVE_BATCH_MAX", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28 mit MOSAIC_INTERLEAVE_ENABLED", prereg: "PREREG_async_search.md" },
    KnobEntry { name: "MOSAIC_INTERLEAVE_FILL_TIMEOUT_US", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28 mit MOSAIC_INTERLEAVE_ENABLED", prereg: "PREREG_async_search.md" },
    // ── Tiling (tiling_solver.rs, self_play.rs) ─────────────────────────────
    KnobEntry { name: "MOSAIC_TILING_CACHE", default: "an (=0 schaltet ab)", status: KnobStatus::Aktiv, purpose: "Tiling-Solver-Memoisierung, bitgleich, -20% Self-Play-Wandzeit (tiling_solver.rs:383)", prereg: "-" },
    KnobEntry { name: "MOSAIC_TILING_CACHE_STATS", default: "aus (nur =1)", status: KnobStatus::Diagnose, purpose: "zaehlt Schluessel-Wiederkehr im Tiling-Solver, kein Cache (tiling_solver.rs:371)", prereg: "-" },
    KnobEntry { name: "MOSAIC_TILING_DUP_STATS", default: "aus (nur =1)", status: KnobStatus::Diagnose, purpose: "zaehlt Dubletten unter den Abschluessen je Tiling-Blatt und Wiederkehr gleicher Grenzzustaende je Suche (tiling_dup_stats.rs), keine Wirkung auf das Spiel", prereg: "PREREG_entity_generation_cost.md par.2" },
    KnobEntry { name: "MOSAIC_TILING_SELECT", default: "0 (Bestandskriterium)", status: KnobStatus::Aktiv, purpose: "Auswahlkriterium unter Top-K-Tilings: 0=punkte*P(Sieg), 1=reines P(Sieg) (tiling_solver.rs:822)", prereg: "PREREG_t37_tiling_criterion.md" },
    KnobEntry { name: "MOSAIC_NET_TILING_TIEBREAK", default: "1 (an = Bestand)", status: KnobStatus::Diagnose, purpose: "Netz-Stichentscheid im TILING der Runden 2-4 (Nutzer 2026-09-17: 'tiling stichentscheid als knopf bauen und im A/B messen'). ACHTUNG, umgekehrte Polung gegenueber den Nachbarn: der BESTAND ist der EINGESCHALTETE Zustand -- bis zum 2026-09-17 war es die harte Konstante NET_TILING_TIEBREAK_ENABLED = true (tiling_solver.rs). 1 = an, bitidentisch: unter den Top-12 Tiling-Abschluessen (NET_TILING_TOPK) entscheidet punkte * P(Sieg) bzw. bei MOSAIC_TILING_SELECT=1 reines P(Sieg), Rundenfenster 2-4, nur mit Evaluator (also nur wo ein Netz das Tiling aufloest). 0 = aus: die Lesestelle faellt weg -- tiling_solver.rs best_first_step_exact_or_valued_with_tiebreak (Zweig 2, dann entscheidet best_first_step_exact, reine Punktemaximierung). Der HEURISTIK-Pfad liest den Knopf strukturell nicht (Elo-Anker unberuehrt): er ruft den Solver mit evaluator = None, und ohne Evaluator wird der Zweig uebersprungen. Messgrund: die Stufe-0-Sonde PREREG_round_transition_search_sampling.md par.16.9c hat gezaehlt, dass der Zweig die exakte lokale Rechnung zu rund 70 Prozent FALSCH ueberstimmt (46 von 156 Kippungen richtig). Der Wert wird als Parameter je SEITE durchgereicht (SearchConfig -> PlayerLoopConfig -> Solver), nicht ueber einen prozessweiten Getter -- sonst waere das A/B 'Champion mit gegen Champion ohne' im selben Prozess nicht fahrbar. Ungueltig (nicht 0 oder 1) -> 1 plus einmalige Warnung. Spec-Feld je Seite (net_tiling_tiebreak), OPTIONAL mit Default 1, damit eingefrorene Specs weiter laden UND weiter dasselbe tun; dieser Env-Wert ist der Default von SearchConfig::from_env", prereg: "PREREG_round_transition_search_sampling.md par.16.10/par.16.11" },
    KnobEntry { name: "MOSAIC_TILING_PUNKTE_W", default: "0.0 (aus)", status: KnobStatus::Aktiv, purpose: "Punkte-Kopf-Blend im Netz-Tiling-Stichentscheid; gemessen wirkungslos (self_play.rs:985; archive/history.md:10715)", prereg: "-" },
    // ── Self-Play / Infrastruktur ───────────────────────────────────────────
    KnobEntry { name: "MOSAIC_SPECIAL_PLANES_OFF", default: "aus", status: KnobStatus::Aktiv, purpose: "Ablation: Planes-Kanaele 77/78 (Spezialfeld-Ertrag und Abstand) auf Null, in beiden Rust-Pfaden und im Python-Zwilling; TEIL DES CACHE-SCHLUESSELS (features.rs::special_planes_off)", prereg: "PREREG_special_tile_yield.md" },
    KnobEntry { name: "MOSAIC_STACK_DRAW_RESEARCH", default: "aus", status: KnobStatus::Diagnose, purpose: "Stapelzug nicht sammelaufloesen: nur der Peek wird angewandt, danach neue Suche (self_play.rs apply_chosen_action_with). Seit 2026-09-18 (PREREG_dome_return_order.md par.12.9, Nutzer 'dann a') wirkt dasselbe JE SEITE ueber das Knoten-Tor (Netz mit Policy-Breite >= 414): solche Seiten spielen Slot, Rueckgabe und Rotation als eigene Suchentscheide, auch wenn dieser Knopf aus ist -- fuer sie ist er ohne zusaetzliche Wirkung. Was in beiden Faellen NICHT mehr laeuft, weil es allein im Aufloeser sitzt: MOSAIC_RETURN_ORDER_MODE. MOSAIC_RETURN_ORDER_RANDOM_P sitzt seit 2026-09-19 zusaetzlich im Knoten-Weg und wirkt dort (berichtigt 2026-09-25)", prereg: "PREREG_chance_nodes.md" },
    KnobEntry { name: "MOSAIC_ACTION_TEMP", default: "0.0 (= aus, rohe Besuchszahlen)", status: KnobStatus::Diagnose, purpose: "Arme S2/S5 der v25-Sockelstruktur: aktionsabhaengige Temperatur fuer die ZUGWAHL im Netz-Self-Play. MODUS, kein Faktor: 1 = Staffel wie im Heuristik-Pfad (n>50 -> 0,7; n>15 -> 0,4; sonst 0,15), 2 = glatte Form (par.14d, Nutzer 2026-09-07): logarithmisch von T 0,2 bei 2 Aktionen bis 0,8 bei 72, ausserhalb gekappt -- die Anker sind gemessen: erstes und neuntes Dezil der DRAFTING-Verteilung (Median 10, n = 8.025 Entscheide). Die fruehere Angabe 'Median 4, Dezil 64' war ueber Drafting UND Tiling gemessen, der Knopf wirkt aber nur im Drafting (par.14g). Gewichte werden visits^(1/T) statt visits; das Policy-ZIEL (completed-Q) bleibt unberuehrt. Bei 0 exakt die rohen Besuchszahlen, bitidentisch (net_mcts::action_temp_mode, self_play::action_temp_weights)", prereg: "PREREG_v25_window.md par.14, par.14d" },
    KnobEntry { name: "MOSAIC_DEVIATE_PROB", default: "0.0 (= aus)", status: KnobStatus::Diagnose, purpose: "Weg C (KataGo, Wu 2019 Anhang D): Wahrscheinlichkeit je Self-Play-Partie, dass GENAU EIN Drafting-Zug von der Suche abweicht; KataGo faehrt 0,05. WO abgewichen wird, ist seit 2026-09-07 kein Knopf mehr, sondern kommt aus der GEMESSENEN Verteilung: erst die Runde aus DEVIATE_ROUND_MASS, dann der 1-basierte Index in der Runde geometrisch mit DEVIATE_DECAY (n = 501.914 Entscheide aus 4.000 Partien; MOSAIC_DEVIATE_MEAN_MOVE ist ersatzlos entfallen). Bei 0.0 wird keine einzige Zusatz-Zufallszahl gezogen (self_play.rs, deviate_prob/deviation_site)", prereg: "PREREG_start_position_seeding.md par.9c, par.9h" },
    KnobEntry { name: "MOSAIC_DEVIATE_CANDIDATES", default: "6", status: KnobStatus::Diagnose, purpose: "Weg C: wie viele legale Aktionen an der Abweichungsstelle gleichverteilt gezogen werden, jede mit EINER Netzbewertung ihres Folgezustands gefiltert; KataGo zieht 3 bis 10, wir nehmen einen festen Wert. Gezogen wird seit 2026-09-09 aus den legalen Aktionen OHNE den Zug der Suche (Parameter exclude von deviation_best_action): vorher konnte die erzwungene Abweichung genau den Suchzug reproduzieren, gemessen in 11 Prozent der Ausfluege des seit 2026-12-28 zurueckgebauten Wegs B (n = 200 Paare, v26-Material). Bleibt nach dem Ausschluss keine Aktion uebrig, gibt es keine Abweichung (self_play.rs, deviate_candidates/deviation_candidates_from/deviation_best_action)", prereg: "PREREG_start_position_seeding.md par.9c, par.9k" },
    KnobEntry { name: "MOSAIC_DEVIATE_MIN_LEGAL", default: "0 (= aus)", status: KnobStatus::Diagnose, purpose: "Weg C, Neuziehen der Stelle: Mindestzahl an Optionen EINSCHLIESSLICH des Suchzugs, die die gezogene Weg-C-Stelle braucht. Darunter (an einer Zweierwahl ist der Abweichzug erzwungen, gemessen 25,9 Prozent der Weg-C-Stellen, meist die Mondwahl) wird dort nicht abgewichen, sondern der Index in derselben Runde neu gezogen: aktueller Index plus geometrische Ziehung mit DEVIATE_DECAY, eigener Strom (DEVIATE_REDRAW_DISTINGUISHER, Zaehler = Nummer des Neuziehens), also die Bestandsziehung bedingt auf spaetere Stellen; endet die Runde vorher, weicht die Partie nicht ab. Rezeptwert 3. Record-Feld deviation.redraws nur bei aktivem Knopf. Bei 0 keine Zusatz-Zufallszahl (self_play.rs, deviate_min_legal/deviation_needs_redraw/redraw_index)", prereg: "PREREG_deviation_diversity_rebuild.md par.3" },
    KnobEntry { name: "MOSAIC_LEAF_SAMPLE_K", default: "0 (= aus)", status: KnobStatus::Diagnose, purpose: "Blatt-Stichprobe der Suche: je Netz-Self-Play-Partie ein Reservoir (Algorithm R, eigener RNG-Strom aus dem Partie-Seed) von k Suchknoten mit Netzaufruf ueber alle Drafting-Suchen des Hauptagenten (nur Einzelbaum-Zweig, keine Zufallsknoten); jedes Blatt wird nach der Hauptpartie mit neu gemischter verdeckter Welt und den Einstellungen der Hauptpartie ausgespielt und schreibt EINEN schlanken Record nach data/leafsample/leafsample_*.pkl. Bei 0 kein Feld, keine Rechnung, keine Zufallszahl; Bereich 0..1000; nicht mit Gegnermodell, Wuerfel-, Aggr-, Tiebreak-Seite kombinierbar (self_play.rs, leaf_sample_k_checked/leaf_sample_conflict; net_mcts.rs, leaf_sampler_offer_tree)", prereg: "PREREG_entity_value_metric_validation.md par.7f" },
    KnobEntry { name: "MOSAIC_DOME_DICE", default: "0 (= aus)", status: KnobStatus::Diagnose, purpose: "Klasse W des asymmetrischen Self-Plays: je Netz-Self-Play-Partie ist EINE Seite (Hash aus dem Partie-Seed, self_play.rs dome_dice_side) die Wuerfel-Seite; waehlt ihre normale Suche eine Plattenaktion (ChooseDomeSlot oder DrawStackPeek, kein Teilzug offen), wuerfelt self_play.rs roll_dome_dice Quelle gleichverteilt ueber die belegten Auslageplaetze und die oberste Stapelplatte (par.5b, DOME_DICE_SOURCE_RULE) und Rotation, den Platz sucht eine eigene deterministische Suche ohne Root-Noise (apply_forced_dome_move). Alle Suchen der Partie (beide Agenten, Startsetzung, Platz- und Rueckgabesuchen) kennen die Regel: an jedem Baumknoten der W-Seite sind die Plattenaktionen EINE Kante 'Platte legen' mit Zufallsknoten und genau EINEM Ausgang, der zugewiesenen Platte (par.3d, DICE_OUTCOME_WIDENING_EXPONENT 0), erzwungene Ein-Aktions-Schritte unter dem Pin ohne eigenen Knoten (SearchConfig dome_dice_side, net_mcts.rs dice_chance_step, par.3b/par.3b1); ihr Policy-Ziel verteilt die Masse der Kante nach dem Prior auf die Plattenaktions-IDs. Von den Teilschritten schreibt nur die Platzwahl einen Record (dice_place, dice_place_ids; Policy-Verlust nur ueber diese IDs, par.3c); Felder dome_dice_side, forced_domes_before, dice_trigger, dome_dice_cost, dice_place, dice_phase nur bei 1. Seit par.5d wuerfelt sie nur bis MOSAIC_DOME_DICE_LAST_ROUND (Default 4 = alle Plattenrunden)", prereg: "PREREG_asymmetric_selfplay.md par.2/par.3a/par.3b/par.3c/par.3d/par.5b" },
    KnobEntry { name: "MOSAIC_DOME_DICE_SIMS", default: "600", status: KnobStatus::Diagnose, purpose: "Klasse W: Sim-Budget der Platzsuche des erzwungenen Plattenzugs (self_play.rs dome_dice_sims); ungueltig oder 0 -> 600 mit Warnung. Wirkt nur bei MOSAIC_DOME_DICE=1", prereg: "PREREG_asymmetric_selfplay.md par.2" },
    KnobEntry { name: "MOSAIC_DOME_DICE_LAST_ROUND", default: "4 (= alle Plattenrunden, Bestand)", status: KnobStatus::Diagnose, purpose: "Klasse W, Eroeffnungs-Wuerfel: letzte Runde (1..4), in der die Wuerfel-Seite wuerfelt; danach ist ihr Plattenzug ein normaler Zug (kein erzwungener Zug, kein Pin), und auch im Suchbaum gibt es fuer Knoten spaeterer Runden keine Plattenkante (SearchConfig dome_dice_last_round, Regel self_play.rs in_dome_dice_phase). Record-Feld dice_phase (Runde <= Grenze) auf jedem Record einer W-Partie; engine_config dome_dice_last_round. Ungueltig -> 4 mit Warnung. Gelesen nur bei MOSAIC_DOME_DICE=1", prereg: "PREREG_asymmetric_selfplay.md par.5d" },
    KnobEntry { name: "MOSAIC_PROFILE_SELFPLAY", default: "aus (nur =1)", status: KnobStatus::Diagnose, purpose: "Self-Play-Zeitprofil je Kategorie (profiling.rs:493)", prereg: "PREREG_gpu_offloading.md" },
    KnobEntry { name: "MOSAIC_ENTITY_NATIVE", default: "aus (nur =1)", status: KnobStatus::Diagnose, purpose: "Eigene Vorwaerts-Inferenz fuer Entity-Netze statt tract (entity_infer.rs, net.rs entity_native_enabled); Lade-Selbstpruefung gegen tract, Fehler statt stillem Rueckfall", prereg: "PREREG_entity_search_generations.md par.10.12" },
    KnobEntry { name: "MOSAIC_ENTITY_NATIVE_SCALAR", default: "aus (nur =1)", status: KnobStatus::Diagnose, purpose: "Testhaken: erzwingt den skalaren Kernel der nativen Entity-Inferenz statt AVX2/FMA (entity_infer.rs avx2_available)", prereg: "PREREG_entity_search_generations.md par.10.12" },
    KnobEntry { name: "MOSAIC_GPU_COLLECTOR", default: "aus (nur =1)", status: KnobStatus::Aktiv, purpose: "Self-Play: Netzauswertung auf der Grafikkarte, ein Sammler je Netz buendelt die Anfragen aller Partien (gpu_collector.rs attach); braucht MOSAIC_ENTITY_NATIVE=1 und Feature ort_cuda_probe, sonst Ladefehler; Partien nicht Zug fuer Zug wiederholbar", prereg: "PREREG_gpu_selfplay_collector.md par.4" },
    KnobEntry { name: "MOSAIC_GPU_COLLECTOR_VERIFY", default: "0", status: KnobStatus::Diagnose, purpose: "So viele Zeilen zu Laufbeginn auch auf dem Prozessor rechnen, Abbruch ueber 0,001 Abweichung (gpu_collector.rs eval)", prereg: "PREREG_gpu_selfplay_collector.md par.5" },
    KnobEntry { name: "MOSAIC_NATIVE_DUMP", default: "ungesetzt", status: KnobStatus::Diagnose, purpose: "Testwerkzeug (nur cargo test --ignored): Zieldatei des bitgenauen Dumps nativer Entity-Ausgaben (entity_infer.rs dump_native_outputs_for_bit_comparison), Bitgleichheit vor/nach Umbau", prereg: "PREREG_entity_value_target.md Bau M2" },
    KnobEntry { name: "MOSAIC_NATIVE_DUMP_MODEL", default: "alphazero_g1-b04_brierbest.onnx", status: KnobStatus::Diagnose, purpose: "Testwerkzeug: Modell (unter models/) fuer MOSAIC_NATIVE_DUMP", prereg: "PREREG_entity_value_target.md Bau M2" },
    KnobEntry { name: "MOSAIC_DATA_DIR", default: "<repo>/data", status: KnobStatus::Aktiv, purpose: "Korpus-Ordner-Override fuer train/self_play/server (config.py:28; Kommentar-Erwaehnung net_mcts.rs:177)", prereg: "PREREG_corpus_dose.md" },
    KnobEntry { name: "MOSAIC_PROFILES_PATH", default: "player_profiles.json im Projektroot", status: KnobStatus::Aktiv, purpose: "Profil-Datei-Override, Pflicht fuer Test-/Zweitinstanzen seit Vorfall 2026-08-02 (player_profiles.py:51)", prereg: "-" },
    KnobEntry { name: "MOSAIC_MEM_LOG_EVERY", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-04: RSS/Commit stehen einmal je Epoche in der Zeitzeile des Trainings (train.py), die Batch-Position war ohne Nutzen", prereg: "-" },
    // ── Diagnose-Spieler / Provokation ──────────────────────────────────────
    KnobEntry { name: "MOSAIC_DOME_POOL_KNOWLEDGE", default: "an (=0 schaltet auf Vollmischung zurueck)", status: KnobStatus::Diagnose, purpose: "Variante A der Kuppelstapel-Informationsmengen: die Wurzel-Determinisierung mischt nur das unbekannte Praefix und fremde Rueckgabe-Bloecke (seit K8 Designs typtreu mit dem Praefix, Typ-Multimenge je Block bleibt), der eigene Block bleibt in Reihenfolge (state.rs::determinize_dome_pool). =0 nur fuer den PRE/POST-Vergleich der Prereg auf demselben Wheel; Erzeugung und Arena fahren AN", prereg: "PREREG_dome_stack_information_sets.md par.15/par.15a" },
    KnobEntry { name: "MOSAIC_FEATURES_FROM_RUST", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: der Python-Zwilling des Merkmalsbauers ist entfernt, der Rust-Weg ist der einzige; der Wert 1 wird still hingenommen, jeder andere bricht ab (retired_towers)", prereg: "PREREG_rust_data_layer.md par.2/par.7/par.9a" },
    KnobEntry { name: "MOSAIC_STACK_DRAW_RESERVATION", default: "aus (Opt-in =1)", status: KnobStatus::Diagnose, purpose: "reparierte Blindzieh-Stopp-Regel: erwartete VERBESSERUNG in einer Einheit statt Niveau gegen Typmittelwert (self_play.rs::resolve_and_apply_stack_draw)", prereg: "PREREG_stack_draw_reservation_rule.md par.5b" },
    KnobEntry { name: "MOSAIC_START_SLOT_P0", default: "ungesetzt (= Bestandswahl)", status: KnobStatus::Diagnose, purpose: "Stufe 0 der Startkuppel-Frage: erzwingt fuer SPIELER 0 den Slot der Startkuppel, Index 0..8 = row*3+col des 3x3-Kuppelrasters (board.rs::empty_slots zaehlt r aussen, c innen). Platte und Rotation waehlt weiter die Handregel, nur eingeschraenkt auf diesen Slot -- gewaehlt wird das beste (Platte, Rotation) dort (self_play.rs::choose_start_placement_with_slot). Ungesetzt oder leer = bitidentischer Bestand; ungueltiger Wert = einmalige Warnung und Bestand; nicht freier Slot = Rueckfall auf den Bestand. Je Partie gelesen (kein OnceLock), damit ein Treiber die neun Slots in EINEM Prozess nacheinander fahren kann. Kein Spec-Feld -- reiner Diagnoseknopf, nie im Gating", prereg: "PREREG_start_dome_choice.md par.4" },
    KnobEntry { name: "MOSAIC_START_SLOT_P1", default: "ungesetzt (= Bestandswahl)", status: KnobStatus::Diagnose, purpose: "wie MOSAIC_START_SLOT_P0, nur fuer SPIELER 1 (self_play.rs::forced_start_slot). In der Stufe-0-Sonde bleibt er ungesetzt: erzwungen wird nur die eigene Seite, die Gegenseite spielt Bestand", prereg: "PREREG_start_dome_choice.md par.4" },
    KnobEntry { name: "MOSAIC_START_SLOT_RANDOM_P", default: "0.0 (= aus)", status: KnobStatus::Diagnose, purpose: "Erzeugungsknopf der Startkuppel-Streuung (Nutzer 2026-09-12: das Netz soll abweichende Startsetzungen KENNEN, nicht einen besseren Slot lernen -- Stufe 0 hat gemessen, dass der Bestandsslot (0,0) der beste ist): Wahrscheinlichkeit JE PARTIE UND JE SPIELER UNABHAENGIG, dass der Slot der Startkuppel gleichverteilt aus den freien Slots des 3x3-Rasters gezogen wird; Platte und Rotation waehlt weiter die Handregel in diesem Slot (choose_start_placement_with_slot). Wirkt NUR in der Self-Play-Erzeugung (self_play.rs::start_placement_step, der aufzeichnende Zweig von unified_game_loop) -- Arena, Gating, Referee, Rundenuebergang und py.rs bleiben Bestand. Der Start-Record einer gestreuten Setzung traegt policy_target_valid=false (der Policy-Kopf soll die Zufallswahl nicht imitieren) und zusaetzlich start_slot_randomized=true, damit eine Sonde sie von den anderen Quellen von policy_target_valid=false (PCR, v2-Vorzug) unterscheiden kann; Value-Labels bleiben gueltig, genau das ist der Zweck. Bei 0.0 wird KEINE einzige Zufallszahl gezogen und kein Feld geschrieben (bitidentisch, self_play.rs::sample_random_start_slot). MOSAIC_START_SLOT_P0/P1 hat VORRANG, wenn gesetzt. Ausserhalb [0,1] -> Default mit einmaliger Warnung. Kein Spec-Feld -- reiner Erzeugungsknopf, steht im Lauf-Manifest (self_play.py --start-slot-random-p)", prereg: "PREREG_start_dome_choice.md par.9b, PREREG_v29_window.md par.6b" },
    KnobEntry { name: "MOSAIC_TIE_MIRROR_P", default: "0.0 (= aus)", status: KnobStatus::Diagnose, purpose: "Spiegelknopf der Erzeugung (Nutzer 2026-09-26: 'Ja bau den spiegelknopf ein. Sollte dann 50:50 Aufteilung sein im self play'): Wahrscheinlichkeit JE PARTIE, dass die deterministische Gleichstandsregel nach RECHTS kippt: die Kandidaten-Reihenfolge des echten Tiling-Zugs (tiling_solver.rs decision_steps: je Musterreihe Rasterspalte absteigend, in best_first_step_inner und top_k_tilings, damit auch Netz-Stichentscheid und Runde-5-Wahl). Muenze aus dem Partie-Seed abgeleitet (tie_mirror.rs tie_mirror_coin, eigener Distinguisher, Partie-RNG unberuehrt), gesetzt thread-lokal NUR in self_play.rs::run_net_self_play (Hauptpartie und Ausflug mit demselben Wert); Arena, Gating, Referee, GUI und Heuristik-Pfade setzen ihn nie. Record-Feld tie_mirrored (true/false auf JEDEM Record der Partie) nur bei p > 0; bei 0.0 kein Wurf, kein Feld, bitidentisch. Nicht gespiegelt: die Tiling-Projektion der Netz-Eingabe (features.rs, project_max_tiling) und der Blatt-Hot-Path solve_max_tiling_points. Ausserhalb [0,1] -> Default mit einmaliger Warnung. Kein Spec-Feld -- reiner Erzeugungsknopf wie MOSAIC_START_SLOT_RANDOM_P, steht im engine_config-Manifest (tie_mirror_p); self_play.py-Flag steht noch aus", prereg: "PREREG_tie_mirror.md" },
    KnobEntry { name: "MOSAIC_LABEL_RNG_SPLIT", default: "aus (Opt-in =1)", status: KnobStatus::Diagnose, purpose: "Code-Review 2026-09-26 #13 (evaluations/review/code_review_2026-09-26_verification.md): rtv- und Bootstrap-Labels ziehen aus einem EIGENEN, aus dem Partie-Seed abgeleiteten Strom statt aus dem Partie-RNG -- derive_search_seed(game_seed ^ LABEL_SEED_DISTINGUISHER, runde*2 + art), art 0 = rtv, 1 = Bootstrap (self_play.rs label_rng/split_label_rng, Muster PREREG_search_rng_split.md). Grund: die Label-Schleifen haben Wanduhr-Deckel (round_transition.rs sample_round_transition_value, round_transition_deep.rs); ein feuernder Deckel aendert die ANZAHL der gezogenen Zufallszahlen, und derselbe Partie-RNG treibt danach den EndTiling-Refill der naechsten Runde. Mit Knopf haengt der Partie-RNG-Verbrauch nicht mehr an der Wanduhr. Wirkt nur, wo Labels gezogen werden (self_play.rs unified_game_loop, Netz-Self-Play und play_one_game mit Netz); Arena und Gating haben labels: None. 1 = an, 0 oder leer = aus, jeder andere Wert = aus mit einmaliger Warnung (getrimmt; bis Code-Review 2026-10-02 #21 schaltete jeder nicht-leere Wert ausser 0 ein). Default aus = bitidentisch (dieselben Aufrufe mit dem Partie-RNG). AN aendert Self-Play-Bytes (andere Label-Stichproben UND ein anderer Refill-Strom ab Runde 2): Golden-Records der Self-Play-Familie gelten dann nicht. OnceLock, VOR dem ersten Lesen setzen. Kein Spec-Feld -- reiner Erzeugungsknopf, steht im engine_config-Manifest (label_rng_split); self_play.py-Flag steht noch aus", prereg: "evaluations/review/code_review_2026-09-26_verification.md #13" },
    KnobEntry { name: "MOSAIC_START_TILE_RANDOM_P0", default: "ungesetzt (= Bestandswahl)", status: KnobStatus::Diagnose, purpose: "Stufe 0 Teil 2 der Startkuppel-Frage (Slot ist geschlossen, (0,0) ist der beste): waehlt fuer SPIELER 0 PLATTE und ROTATION der Startkuppel GLEICHVERTEILT aus den Kandidaten des Slots, den die Handregel gewaehlt haette (also (0,0), oder der Slot aus MOSAIC_START_SLOT_P0, falls gesetzt), statt sie nach Farbzaehlern der Sonnenfelder zu bewerten. Bis zu 12 Kandidaten je Partie (3 Auslage-Platten x 4 Rotationen). Werte 0 (= Bestand) und 1 (= streuen); ungesetzt, leer oder ungueltig = Bestand, bitidentisch, KEINE Zufallszahl gezogen. Der Zufall kommt aus einem je Partie und Spieler aus game_seed abgeleiteten Strom (Arena, self_play.rs::play_arena_game, Muster PREREG_search_rng_split) bzw. aus dem Partie-RNG (Self-Play, self_play.rs::start_placement_step_with_random_p) -- die Partie bleibt reproduzierbar. Wirkt in der Heuristik-Arena (mosaic_rust.arena_match) und im aufzeichnenden Self-Play; Referee, Rundenuebergang und py.rs reichen keinen RNG durch und bleiben Bestand, ebenso jede GESUCHTE Startsetzung (MOSAIC_START_BY_SEARCH). Ein gestreuter Start-Record traegt policy_target_valid=false und start_tile_randomized=true. Je Startsetzung gelesen (kein OnceLock), damit ein Treiber beide Arme in EINEM Prozess faehrt. Kein Spec-Feld -- reiner Diagnoseknopf, nie im Gating (self_play.rs::random_start_tile_enabled/sample_random_start_tile)", prereg: "PREREG_start_dome_choice.md par.9a Punkt 1" },
    KnobEntry { name: "MOSAIC_START_TILE_RANDOM_P1", default: "ungesetzt (= Bestandswahl)", status: KnobStatus::Diagnose, purpose: "wie MOSAIC_START_TILE_RANDOM_P0, nur fuer SPIELER 1 (self_play.rs::random_start_tile_enabled). In der Sonde start_dome_tile_probe.py bleibt er ungesetzt: gestreut wird nur die eigene Seite, die Gegenseite spielt Bestand", prereg: "PREREG_start_dome_choice.md par.9a Punkt 1" },
    KnobEntry { name: "MOSAIC_UPDATE_FEATURE_FIXTURE", default: "aus (Opt-in =1)", status: KnobStatus::Diagnose, purpose: "schreibt die Feature-Golden-Fixture neu statt zu pruefen; NUR fuer gewollte Feature-Aenderungen (features.rs::maybe_update_fixture)", prereg: "-" },
    KnobEntry { name: "MOSAIC_UPDATE_NET_PARITY_FIXTURE", default: "aus (Opt-in =1)", status: KnobStatus::Diagnose, purpose: "schreibt die Netz-Paritaets-Fixture (engine/tests/fixtures/net_parity_champion.txt) neu statt zu pruefen; Pflicht-Schritt bei jedem Champion-Wechsel, siehe docs/promotion_checklist.md 5d (self_play.rs::maybe_update_net_parity_fixture)", prereg: "-" },
    KnobEntry { name: "MOSAIC_VOLLE_VERSORGUNG", default: "aus (=1 oder true)", status: KnobStatus::Diagnose, purpose: "Versorgungs-Deckenprobe: Fabriken deterministisch aus vollem Farbkreis (state.rs:208)", prereg: "PREREG_placement_side.md par.10" },
    KnobEntry { name: "MOSAIC_PLATTENKOPF_GAMES", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-20: die #[ignore]-Messtests in scoring.rs waren die einzige Lesestelle und wurden im Test-Review (Stufe 2) entfernt", prereg: "-" },
    KnobEntry { name: "MOSAIC_PLATTENKOPF_SIMS", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-20: Lesestelle (die #[ignore]-Messtests in scoring.rs) im Test-Review (Stufe 2) entfernt", prereg: "-" },
    KnobEntry { name: "MOSAIC_FROZEN_STATES_JSON", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: die Entscheidungsgleichheits-Tests der Verschraenkung waren die einzige Lesestelle", prereg: "PREREG_gpu_inference_path.md" },
    // ── Training / Anzeige (Python) ─────────────────────────────────────────
    KnobEntry { name: "MOSAIC_DATA_EXCLUDE", default: "unset (Regex)", status: KnobStatus::Aktiv, purpose: "Fenster-Pinning: Dateien vor Cache-Key-Bildung und Training ausschliessen (corpus_dataset.py, MosaicDataset.__init__)", prereg: "-" },
    KnobEntry { name: "MOSAIC_MOON_TARGET_SOURCE", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-21: Lesestelle (file_cache_key.py _moon_target_source_key) samt moon_target_from_policy, --moon-target-source und den Cache-Schluessel-Markern im Rueckbau Schritt 10 entfernt (Arm v29-b04 played hat nicht getragen, PREREG_moon_stack_order.md par.12). Nur noch leer oder label ist erlaubt; jeder andere Wert bricht train.py und build_cache_incremental.py ab (retired_towers.retired_env_error). Der Bestand (label) hatte nie einen Schluessel-Marker und bleibt unveraendert", prereg: "-" },
    KnobEntry { name: "MOSAIC_CACHE_FINAL_MARGIN", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: E2-Arm (Margen-Schwellen) samt Cache-Feld final_margin entfernt; ein Wert 1 bricht train.py und build_cache_incremental.py ab (retired_towers)", prereg: "PREREG_evaluator_pretests.md par.4; PREREG_v34_window.md par.3" },
    KnobEntry { name: "MOSAIC_CACHE_ROOT_MARGIN_MOMENTS", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-21: Lesestelle (file_cache_key.py, Cache-Bau) im Rueckbau von Weight Decay und Form-Ziel entfernt (Verdikt PREREG_entity_g3_experiment_plan.md par.13a); ein gesetzter Wert wird still ignoriert. Rust schreibt die Record-Felder root_margin_mean/root_margin_sq_mean weiter", prereg: "-" },
    KnobEntry { name: "MOSAIC_CACHE_MARGIN_DIST", default: "aus (nur =1)", status: KnobStatus::Aktiv, purpose: "Ast M (Margin-Verteilungs-Kopf, Stufe M0): beim Cache-Bau die Zusatzfelder margin_eff_final (effektive Endmargin aus den geklemmten scores, Gleichstand nach winner auf +-1, NaN bei unbekanntem Ausgang) und margin_now (Differenz der angezeigten Punktestaende im Record-Zustand) schreiben; geht in BEIDE Cache-Schluessel ein (file_cache_key.py, Marker |margindist_v1 bzw. +margindist_v1), ohne Knopf bleiben alle Schluessel und Bloecke unveraendert. train.py --value-head margin setzt und verlangt ihn. Der Rust-Code liest den Knopf nicht, er ist hier nur registriert", prereg: "PREREG_entity_search_generations.md par.4j" },
    KnobEntry { name: "MOSAIC_MASK_DICE_TRIGGER", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-21: Lesestelle (file_cache_key.py _mask_dice_trigger_key) und Maske (corpus_dataset.py asymmetric_policy_masked) im Rueckbau Schritt 10 entfernt (Arm nicht mehr verfolgt, PREREG_asymmetric_selfplay.md); ein Wert 1 bricht train.py und build_cache_incremental.py ab (retired_towers.retired_env_error). Das Record-Feld dice_trigger schreibt die Rust-Erzeugung weiter", prereg: "-" },
    KnobEntry { name: "MOSAIC_TILING_CELL_POLICY", default: "aus (nur =1)", status: KnobStatus::Aktiv, purpose: "Netz-Tiling S1/S2, Trainingsseite: beim Cache-Bau Policy-Ziel ueber die Zell-IDs 415..450 fuer Tiling-Records, pol_w = 1, Maske = legale Zell-IDs; chooser s0 (nur Platzierungsschritte) als One-hot, chooser s2 als volle completed-Q-Verteilung (corpus_dataset.py:417 tiling_cell_policy_distribution, Leser file_cache_key.py:214 _tiling_cell_policy_key). Geht in BEIDE Cache-Schluessel ein (Marker tilingcellpolicy_v1). Der Rust-Code liest den Knopf nicht, er ist hier nur registriert", prereg: "PREREG_entity_net_tiling.md par.4i-b Punkt 3, par.4i" },
    KnobEntry { name: "MOSAIC_CHIP_POLICY", default: "aus (nur =1)", status: KnobStatus::Aktiv, purpose: "Netz-Tiling S3, Trainingsseite (par.4i-h-7): setzt config.NUM_ACTIONS 451 -> 467 (nur beim Import, der Knopf muss bei Prozessstart in der Umgebung stehen) und baut beim Cache-Bau ein Policy-Ziel fuer Chip- und Aufhoer-Schritte (chooser s0): Reihen-ID 395+row und Aufhoeren 1 plus Chip-Art-IDs 451..465 und Abschluss 466, pol_w = 1 (engine/py/chip_policy_target.py chip_policy_distribution, Leser file_cache_key.py _chip_policy_key). Geht in BEIDE Cache-Schluessel ein (Marker chippolicy_v1). Der Rust-Code liest den Knopf nicht, er ist hier nur registriert", prereg: "PREREG_entity_net_tiling.md par.4i-h-7" },
    KnobEntry { name: "MOSAIC_CHIP_STAGE_FEATURES", default: "aus (nur =1)", status: KnobStatus::Aktiv, purpose: "Netz-Tiling S3, Eingangsblock offene Chip-Stufe (par.4i-h-7): der PYTHON-Encoder haengt 36 Werte (gewaehlte Reihe One-hot, bisher genommene Chip-Arten, Chip-Arten der Hand) GANZ hinten an den Flachvektor, config.INPUT_SIZE +36 (888 -> 924, 918 -> 954; nicht kombinierbar mit MOSAIC_MARGIN_NOW_BOOKED); zusammen mit MOSAIC_CHIP_POLICY zerlegt der Cache-Bau Chips-Records in Teilschritt-Zeilen (chip_policy_target.chip_substep_rows); geht in BEIDE Cache-Schluessel ein (Marker chipstage_v1). Leser: engine/py/chip_stage_features.py. Der Rust-Code liest den Knopf NICHT: der Merkmalsbau entscheidet an der Flach-Breite des Modells (chip_stage.rs chip_stage_base_width, features.rs features_for_layout_with_chip_stage)", prereg: "PREREG_entity_net_tiling.md par.4i-h-7" },
    KnobEntry { name: "MOSAIC_MASK_DICE_PHASE_VALUE", default: "aus (nur =1)", status: KnobStatus::Diagnose, purpose: "Klasse W, Eroeffnungs-Wuerfel, Trainingsseite: beim Cache-Bau Wertgewicht 0 fuer Records mit dice_phase = true (beide Seiten); der Cache traegt dann das Zusatzfeld value_weights, train.py nimmt es in denselben Gewichtsweg wie --exclude-round5 (Wert/WDL, Punkte, Gegnerpunkte, Margen-Schwellen; Policy-, Ownership-, Endgame- und Ranking-Ziele unberuehrt). Ohne Knopf kein Feld, Datensatz und Tupel-Form byte-identisch. Geht in BEIDE Cache-Schluessel ein (Leser file_cache_key.py _mask_dice_phase_value_key). Der Rust-Code liest den Knopf nicht, er ist hier nur registriert", prereg: "PREREG_asymmetric_selfplay.md par.5d" },
    KnobEntry { name: "MOSAIC_SUPPLY_DEMAND_FEATURES", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28: Angebots-Bedarfs-Block (E4) gemessen und verworfen, in Rust entfernt (PREREG_v34_window.md par.10)", prereg: "PREREG_v34_window.md par.10" },
    KnobEntry { name: "MOSAIC_CHIP_MEMORY_FEATURES", default: "aus (nur =1)", status: KnobStatus::Aktiv, purpose: "Ast C (Chip-Gedaechtnis): der PYTHON-Encoder haengt die 30 Werte aus chip_memory.rs (15 Chip-Arten verdeckt, 15 ausgegeben von beiden Spielern, je Art auf den vollen Vorrat normiert) ganz hinten an den Flachvektor, hinter der Basis, config.INPUT_SIZE +30 (888 -> 918; Cache-Bau, Training, Python-Sonden); geht in BEIDE Cache-Schluessel ein (Marker |chipmemory_v1 bzw. +chipmemory_v1, zusaetzlich zur Breite). Leser: engine/py/chip_memory_features.py (Wheel-Export chip_memory_values_from_json). Der Rust-Code liest den Knopf NICHT: Suche, Self-Play und Arena entscheiden an der Flach-Breite des Modells (918/1217, chip_memory.rs chip_memory_wanted, pending_stage.rs flat_blocks)", prereg: "PREREG_entity_search_generations.md par.4m" },
    KnobEntry { name: "MOSAIC_MARGIN_NOW_BOOKED", default: "aus (nur =1)", status: KnobStatus::Aktiv, purpose: "Ast M, offene Rundenabrechnung in den verbuchten Stand: der PYTHON-Encoder haengt 2 Werte aus margin_booked.rs (gebuchter Abzug der naechsten Rundenabrechnung je Spieler: belegte Strafleiste, Startspielerstein, Fliesen sicher unplatzierbarer Reihen, geklemmt gegen den angezeigten Stand; Ego zuerst, Skala /100 wie die Punkte-Spalten) GANZ hinten an den Flachvektor, hinter Basis und Chip-Gedaechtnis, config.INPUT_SIZE +2 (888 -> 890, 918 -> 920); das Cache-Feld margin_now (MOSAIC_CACHE_MARGIN_DIST) traegt dann m_now MIT Buchung; geht in BEIDE Cache-Schluessel ein (Marker |marginbooked_v1 bzw. +marginbooked_v1, zusaetzlich zur Breite). Leser: engine/py/margin_booked_features.py (Wheel-Exporte margin_booked_values_from_json, pending_settlement_deductions_from_json), corpus_dataset.margin_now_of_step. Der Rust-Code liest den Knopf NICHT: Merkmalsbau und Margin-Kopf (m_now) entscheiden an der Flach-Breite des Modells (890/920 und die Zwischenstufen-Breiten + 2, margin_booked.rs margin_booked_wanted, pending_stage.rs flat_blocks, entity_infer.rs margin_now_from_flat); die Suche (net_mcts.rs floor_penalties) ist unberuehrt", prereg: "PREREG_entity_search_generations.md par.6c" },
    KnobEntry { name: "MOSAIC_PENDING_STAGE_FEATURES", default: "aus (nur =1)", status: KnobStatus::Aktiv, purpose: "Zwischenstufen-Block (fester Eingang der g4-Netze): der PYTHON-Encoder haengt die 299 Werte aus pending_stage.rs (schwebende erste Stufe von Rotation, Rueckgabe-Kopf und Mondreihenfolge, dazu die Stapel-Stufe) hinter der Basis und VOR Chip-Gedaechtnis und Rundenabrechnung an, config.INPUT_SIZE +299 (888 -> 1187, mit Chip-Gedaechtnis 1217, mit Buchung jeweils +2, g4: 920 -> 1219; Cache-Bau, Training, Python-Sonden); geht in BEIDE Cache-Schluessel ein (Marker |pendingstage_v1 bzw. +pendingstage_v1, zusaetzlich zur Breite). Kombinierbar mit MOSAIC_NO_SOLVER_INPUTS (Breite je 92 weniger, seit 2026-12-22); nicht kombinierbar mit MOSAIC_CHIP_STAGE_FEATURES (pending_stage_features.pending_stage_config_error). Leser: engine/py/pending_stage_features.py (Wheel-Export pending_stage_values_from_json, liest das Record-Feld pending_stage), train.py widen_flat_input_weight (Warmstart fuegt die Nullspalten an der Stelle des Blocks ein). Der Rust-Code liest den Knopf NICHT: der Merkmalsbau entscheidet an der Flach-Breite des Modells (pending_stage.rs flat_blocks); der Gegner-Pass der Suche bekommt den Block genullt (features.rs features_for_net_other_view)", prereg: "PREREG_entity_input_sight_gaps.md par.7a" },
    KnobEntry { name: "MOSAIC_NO_SOLVER_INPUTS", default: "aus (nur =1)", status: KnobStatus::Aktiv, purpose: "S4-Eingangsvariante: der PYTHON-Encoder laesst die 92 Loeser-Werte aus dem Flachvektor weg (estimated_score je Spieler, Indizes 89 und 141 des Bestandsvektors, plus die 90 Werte der Tiling-Projektion ab 794), config.INPUT_SIZE 888 -> 796 (mit Chip/Buchung 826/798/828; Cache-Bau, Training, Python-Sonden); config.LEGACY_INPUT_SIZE bleibt die Bestandsbreite, an der die Block-Schaltstellen entscheiden; FLAT_OPP_SCORE_INDEX 140 -> 139; geht in BEIDE Cache-Schluessel ein (Marker |nosolverinputs_v1 bzw. +nosolverinputs_v1, zusaetzlich zur Breite). Der Rust-Code liest den Knopf NICHT: Suche, Self-Play und Arena entscheiden an der Flach-Breite des Modells (features.rs::solver_free_legacy_width, features_for_layout; entity_infer.rs margin_now_from_flat). Dann auch kein Loeseraufruf im Merkmalsbau. Leser: engine/py/neural_net.py, config.py, file_cache_key.py, corpus_dataset.py", prereg: "PREREG_entity_net_tiling.md par.4i-f" },
    KnobEntry { name: "MOSAIC_NO_SOLVER_WARMSTART", default: "fresh", status: KnobStatus::Aktiv, purpose: "Warmstart der Eingangsschicht von der Bestandsbreite auf die Breite OHNE Loeser-Werte (train.py narrow_flat_input_weight): fresh = flat_branch.0 (Gewicht und Bias) startet frisch, slice = die 92 Spaltenstellen der Loeser-Werte fallen weg, die uebrigen Spalten werden uebernommen. Wirkt nur mit MOSAIC_NO_SOLVER_INPUTS=1 und einem Start-Checkpoint der Bestandsbreite. Anderer Wert bricht ab", prereg: "PREREG_entity_net_tiling.md par.4i-f" },
    KnobEntry { name: "MOSAIC_FEATURE_FORMULA", default: "1 (Bestand; erlaubt 1, 2)", status: KnobStatus::Aktiv, purpose: "Merkmalsformel 2 (par.4i-h-11, Befunde 1 und 2): Trainingsseite. Unter 2 bauen die pyo3-Exporte state_features_from_json/state_planes_from_json mit formula=2: Flach-Abschnitt 11 und Planes-Kanal 76 rechnen mit still_reachable_colors statt remaining_colors (B1), der Sichtwert P.14 tiled_max_row ist ausserhalb des Tilings -1 (B2). Nur mit MOSAIC_FEATURES_FROM_RUST=1 (feature_formula_config_error), nicht mit der Tuerme-Bauform; geht in BEIDE Cache-Schluessel ein (Zusatz +ff2, unter 1 byte-gleiche Schluessel); train.py setzt einen Marker-Puffer im state_dict, der Export schreibt daraus mosaic.feature_formula=2 in die ONNX-Metadaten. Die Engine liest den Knopf NICHT: Suche, Self-Play und Arena entscheiden an der Kennung des geladenen Netzes (feature_formula.rs, features::features_for_net). Leser: engine/py/feature_formula.py", prereg: "PREREG_entity_net_tiling.md par.4i-h-11" },
    KnobEntry { name: "MOSAIC_CARRIER_MANIFEST", default: "LEER (kein Manifest, jede Datei traegt Policy)", status: KnobStatus::Aktiv, purpose: "Dateiname des Policy-Traeger-Manifests im Korpus-Ordner; Default seit 2026-08-29 leer, der alte v20-Default war tot (corpus_dataset.py, MosaicDataset.__init__)", prereg: "PREREG_v21_window.md" },
    KnobEntry { name: "MOSAIC_IGNORE_POLICY_TARGET_VALID", default: "aus (nur =1)", status: KnobStatus::Aktiv, purpose: "Traeger-A/B Arm B: setzt GENAU die Policy-Maskierung aus `policy_target_valid=false` aus, sodass der Policy-Kopf auch die Vorzugszuege des v2-Lehrers sieht (Wirkstelle corpus_dataset.py, MosaicDataset.__init__). Einmal beim Import gelesen (neural_net.py, `_IGNORE_PTV`), damit derselbe Prozess die Semantik nicht auf halber Strecke wechselt, und im Cache-Schluessel (`+ignore_ptv_v1` in corpus_dataset.py, `|ignore_ptv_v1` in file_cache_key.py) -- sonst zoege der zweite Lauf still den Cache des ersten. Die anderen Nullsetzungen (Tiling/Start, Traeger-Manifest, PCR) bleiben unberuehrt", prereg: "PREREG_v22_window.md par.4" },
    KnobEntry { name: "MOSAIC_POLICY_TARGET_SQUARED", default: "aus (nur =1)", status: KnobStatus::Diagnose, purpose: "Liest einen vorhandenen Fenster-Cache mit dem bis 2026-12-30 quadrierten Policy-Ziel (Schluesselteil 2.0 statt policy_raw_v1, corpus_dataset.py); BAUEN laesst sich damit nichts (file_cache_key.py refuse_squared_policy_build). Nur fuer g4-b24, damit der Arm sich von g4-b20 allein durch vertauschte Fabriken unterscheidet; faellt mit dem Verdikt weg", prereg: "PREREG_factory_permutation_augmentation.md par.5a" },
    KnobEntry { name: "MOSAIC_CACHE_NOPACK", default: "aus (nur =1)", status: KnobStatus::Aktiv, purpose: "erzwingt unkomprimiertes Cache-Format statt Bitpacking, eigener Cache-Key (corpus_dataset.py; Cache-Key in file_cache_key.py, per_file_cache_key)", prereg: "PREREG_v21_window.md" },
    KnobEntry { name: "MOSAIC_BOOTSTRAP_COHERENCE", default: "off (einziger Alternativwert: sum1)", status: KnobStatus::Aktiv, purpose: "Arm K: normiert die beiden gespeicherten bootstrap_value-Eintraege eines Zustands auf Summe 1, BEVOR sie ins WDL-Ziel geblendet werden (corpus_dataset.py, _bootstrap_coherence_mode). Befund-Basis: die Paarsumme liegt bei ~1,13-1,14 statt 1, das Label-Netz ist beidseitig ~+5 pp zu optimistisch. Zieldefinition, also im Cache-Schluessel BEIDER Namensraeume (+bscoh_<modus>_v1 im Fenster-Key, |bscoh_<modus>_v1 im Datei-Key) und im Trainings-Manifest (bootstrap_coherence); ein unbekannter Wert bricht ab, statt still auf off zu fallen. Default aus, Eintaktung bewusst spaet -- er entwertet als einziger Arm alle Cache-Bloecke", prereg: "PREREG_heuristic_v2_long_rows.md par.3b.3" },
    KnobEntry { name: "MOSAIC_BOOTSTRAP_SOURCE", default: "ungesetzt (= Bestand: Netz-Rollout bootstrap_value)", status: KnobStatus::Diagnose, purpose: "Arm v35-b04, Trainingsseite: QUELLE des TD-Bootstraps im WDL-Wertziel beim Cache-Bau. Einziger Wert margin: bvp = sigmoid(Endmarge des Ziehers / b) mit b aus MOSAIC_BOOTSTRAP_MARGIN_SCALE, Endmarge wie final_margin_of_step (engine/py/margin_bootstrap.py), Marker bootstrapmargin_b<b>_v1 in BEIDEN Cache-Schluesseln; mit MOSAIC_BOOTSTRAP_COHERENCE=sum1 harter Abbruch. Jeder andere Wert bricht ab (file_cache_key.py). Die Trajektorien-Quellen sind seit 2026-12-28 entfernt. Der Rust-Code liest den Knopf nicht, er ist hier nur registriert", prereg: "PREREG_v35_window.md par.12a, par.19" },
    KnobEntry { name: "MOSAIC_BOOTSTRAP_HORIZON_ROUNDS", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28 mit dem Trajektorien-Bootstrap; train.py und build_cache_incremental.py brechen bei gesetztem Wert ab (retired_towers)", prereg: "PREREG_v35_window.md par.12a" },
    KnobEntry { name: "MOSAIC_BOOTSTRAP_MARGIN_SCALE", default: "ungesetzt (bei MOSAIC_BOOTSTRAP_SOURCE=margin Pflicht)", status: KnobStatus::Diagnose, purpose: "Skala b in Punkten (endliche Zahl > 0) des Margen-Bootstraps sigmoid(Endmarge / b) im WDL-Wertziel (MOSAIC_BOOTSTRAP_SOURCE=margin, Arm v35-b04): Marge 0 -> 0,5, Marge +b -> sigmoid(1). Fehlt b bei Quelle margin, ist b <= 0 oder nicht endlich oder ohne Quelle gesetzt: harter Abbruch (file_cache_key.py). Steht kanonisch (z. B. b20 oder b12.5) im Marker beider Cache-Schluessel. Der Rust-Code liest den Knopf nicht, er ist hier nur registriert", prereg: "PREREG_v35_window.md par.14" },
    KnobEntry { name: "MOSAIC_RECORD_PLAYED_ACTION", default: "aus (nur =1)", status: KnobStatus::Diagnose, purpose: "Zugvergleich: 1 = Drafting-Records der Spielschleife tragen played_action (tatsaechlich angewandte Aktion nach Suche, Rueckgabe-Streuung und Weg C, env-dict des Vor-Zustands; fehlt bei Wuerfel-Ausloesern). Rein additiv, Zug/Ziel/RNG unberuehrt; aus = Records bytegleich. engine_config record_played_action; Konsument tools/probes/swarm_move_agreement.py", prereg: "PREREG_entity_g2_window.md par.4c" },
    KnobEntry { name: "MOSAIC_BOOTSTRAP_TRAJ_LAMBDA", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28 mit dem Trajektorien-Bootstrap (retired_towers)", prereg: "PREREG_v35_window.md par.19.1" },
    KnobEntry { name: "MOSAIC_BOOTSTRAP_TRAJ_OPPONENT", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28 mit dem Trajektorien-Bootstrap (retired_towers)", prereg: "PREREG_v35_window.md par.19.2" },
    KnobEntry { name: "MOSAIC_BOOTSTRAP_TRAJ_MIX", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28 mit dem Trajektorien-Bootstrap (retired_towers)", prereg: "PREREG_v35_window.md par.19.3" },
    KnobEntry { name: "MOSAIC_BOOTSTRAP_TRAJ_CONF_SCALE", default: "-", status: KnobStatus::Tot, purpose: "entfallen 2026-12-28 mit dem Trajektorien-Bootstrap (retired_towers)", prereg: "PREREG_v35_window.md par.19.5" },
    KnobEntry { name: "MOSAIC_TD_LAMBDA", default: "0.5 (= bisherige Konstante neural_net.TD_LAMBDA)", status: KnobStatus::Diagnose, purpose: "Arm v35-b14 (Trainingsseite): Gewicht des Bootstraps im TD-Blend TD_LAMBDA x Bootstrap + (1 - TD_LAMBDA) x Ausgang beim Cache-Bau (values_wdl UND die tanh-Ziele values/points_forecast/opp_points_forecast), bis 2026-10-08 die Konstante neural_net.TD_LAMBDA; einmal beim Import von neural_net gelesen (file_cache_key.py td_lambda_from_env), auch von train.py _destretch_wdl_target und im Trainings-Manifest (TD_LAMBDA). Endliche Zahl in (0, 1], sonst harter Abbruch. Der Wert steht als TD_LAMBDA in beiden Cache-Schluesseln, abweichend von 0.5 zusaetzlich der Marker tdlambda<wert>_v1. Der Rust-Code liest den Knopf nicht, er ist hier nur registriert", prereg: "PREREG_v35_window.md par.19.4" },
    KnobEntry { name: "MOSAIC_CACHE_F32", default: "aus (nur =1)", status: KnobStatus::Aktiv, purpose: "float32 statt float16 fuer states/policies im Cache, Notausstieg (corpus_dataset.py, _cache_f32_active)", prereg: "-" },
    KnobEntry { name: "MOSAIC_PLANES_LAZY", default: "aus (nur =1)", status: KnobStatus::Aktiv, purpose: "lazy HDF5-Pro-Index-Zugriff statt Planes-in-RAM, nur fuer knappes RAM (corpus_dataset.py, _maybe_load_planes_eager)", prereg: "-" },
    KnobEntry { name: "MOSAIC_PLANES_H5_DIR", default: "unset", status: KnobStatus::Diagnose, purpose: "Planes-HDF5 aus anderem Ordner oeffnen, OneDrive-Ausschlusstest (corpus_dataset.py)", prereg: "-" },
    KnobEntry { name: "MOSAIC_POLICIES_DENSE", default: "aus (nur =1)", status: KnobStatus::Aktiv, purpose: "Notausgang der duennen Policy-Ziele: haelt das Feld policies im RAM wieder dicht statt in CSR-Form (engine/py/sparse_policies.py, compact_policies; Wirkstelle corpus_dataset.MosaicDataset beim Laden aus HDF5 und nach dem Cache-Bau). Inhalt bitgleich, nur der Speicher unterscheidet sich (g1-Fenster 3,0 GB dicht gegen 71 MB duenn, evaluations/artifacts/sparse_policies_check.json); kein Cache-Schluessel. Der Rust-Code liest den Knopf nicht, er ist hier nur registriert", prereg: "PREREG_entity_search_generations.md par.6c" },
    KnobEntry { name: "MOSAIC_VAL_POOL", default: "unset (Regex auf den Dateinamen)", status: KnobStatus::Aktiv, purpose: "schraenkt die KANDIDATEN des Val-Splits ein: was nicht matcht, geht garantiert in den Trainings-Teil (train.py:536). Fuer Warmstarts von einem Modell, das eine Teilmenge desselben Korpus schon trainiert hat -- ein frei gezogener Val-Split enthielte dessen Dateien, und `--select-by-brier` waehlte den Checkpoint auf einem mitgesehenen Mass. Zu kleiner Pool = harter Abbruch statt stillschweigend kleinerem Val-Split; der Regex steht im Trainings-Manifest (train.py:505)", prereg: "PREREG_v22_window.md par.6" },
    KnobEntry { name: "MOSAIC_DISPLAY_CAL", default: "an (=0 schaltet ab)", status: KnobStatus::Aktiv, purpose: "Platt-Kalibrierung der ANGEZEIGTEN Gewinnwahrscheinlichkeit, nicht der Suche (server.py:1409)", prereg: "evaluations/artifacts/platt_fit_v21.json" },
    KnobEntry { name: "MOSAIC_DISPLAY_CAL_A", default: "-0.0033", status: KnobStatus::Aktiv, purpose: "Platt-A der Anzeige-Kalibrierung, modellspezifisch (server.py:1407)", prereg: "evaluations/artifacts/platt_fit_v21.json" },
    KnobEntry { name: "MOSAIC_DISPLAY_CAL_B", default: "0.9060", status: KnobStatus::Aktiv, purpose: "Platt-B der Anzeige-Kalibrierung, modellspezifisch (server.py:1408)", prereg: "evaluations/artifacts/platt_fit_v21.json" },
    KnobEntry { name: "MOSAIC_SERVER_DEBUG", default: "aus (=1 schaltet den Flask-Debugger ein)", status: KnobStatus::Diagnose, purpose: "Flask-Debug-Modus der GUI (server.py __main__); Default aus, weil der Werkzeug-Debugger Code ausfuehren laesst", prereg: "evaluations/review/code_review_2026-09-26_verification.md #21" },
    // ── Geplante Knoepfe (Prereg-beschrieben, im Arbeitsbaum nicht verdrahtet) ──
    // ── Infrastruktur ausserhalb der Engine ─────────────────────────────────
    KnobEntry { name: "MOSAIC_SERVER_RELOAD", default: "aus (Opt-in =1)", status: KnobStatus::Aktiv, purpose: "Werkzeug-Auto-Reloader des Spielservers wieder einschalten (server.py, __main__-Block); Default AUS, weil der Stat-Reloader den ganzen Projektbaum beobachtet und jede .py-Aenderung laufende Partien neu startete (Vorfall 2026-08-29, docs/pitfalls.md)", prereg: "-" },

    // ── Tote Knoepfe (dokumentiert statt geraten) ───────────────────────────
    KnobEntry { name: "MOSAIC_AGGR_OWN_Q_EPS", default: "-", status: KnobStatus::Tot, purpose: "entfernt 2026-12-15 (Rueckbau Stoerer-Arm, Klasse S): die Trainings-Maske gibt es nicht mehr, eine gesetzte Variable bricht den Lauf ab (retired_arms.py). Der Rust-Code liest den Knopf nicht; der Eintrag bleibt, weil Kommentare in engine/py den Namen noch nennen", prereg: "PREREG_asymmetric_selfplay.md par.10" },
    KnobEntry { name: "MOSAIC_TORCH_IPC_ENABLED", default: "-", status: KnobStatus::Tot, purpose: "Weg A (Torch-IPC) samt net_ipc.rs/torch_ipc_server.py entfernt 2026-08-15, gemessen verworfen", prereg: "PREREG_gpu_inference_path.md par.9" },
];

/// JSON-Export der Registratur -- von `lib.rs::knob_registry_json`
/// (PyO3-Bindung, Muster `engine_config_json`) und
/// `tools/generate_knob_docs.py --wheel` konsumiert.
pub fn registry_json() -> String {
    let entries: Vec<serde_json::Value> = KNOBS
        .iter()
        .map(|k| {
            serde_json::json!({
                "name": k.name,
                "default": k.default,
                "status": k.status.as_str(),
                "purpose": k.purpose,
                "prereg": k.prereg,
            })
        })
        .collect();
    serde_json::json!({ "knobs": entries, "count": KNOBS.len() }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    /// A9 (`PREREG_code_cleanup_closeout.md` par.3 Punkt 6): Marker einer
    /// LESESTELLE in Rust. Der Waechter zaehlte bis 2026-09-11 jedes
    /// TEXTVORKOMMEN eines `MOSAIC_*`-Namens -- ein Knopf galt damit als
    /// "im Code", solange irgendein Kommentar oder irgendein Werkzeug ihn
    /// noch nannte. Genau so haben `MOSAIC_PHASE_STAGE/_AMP/_PEAK` ueber
    /// Monate als lebendig gegolten, obwohl die Engine sie nicht mehr liest
    /// (ihre frueheren Leser `plate_builder.rs::phase_wirkt_auf`/
    /// `spalten_phase` existieren nicht mehr; `tools/probes/phase_sweep.py`
    /// setzte sie weiter).
    ///
    /// `_env(`/`_env_local(`/`_env_once(` decken die Leser-Helfer im Baum ab
    /// (`read_f64_env`, `read_f64_env_local`, `read_bool_env_once`),
    /// `probe_usize(` die Sonden-Leser in `scoring.rs`. `set_var(`/
    /// `remove_var(` stehen BEWUSST nicht hier: Setzen ist keine Lesestelle.
    const RUST_READ_MARKERS: [&str; 8] = [
        "env::var(",
        "env::var_os(",
        "var_os(",
        "getenv(",
        "_env(",
        "_env_local(",
        "_env_once(",
        "probe_usize(",
    ];

    /// Dasselbe fuer Python (`os.environ.get("NAME")`, `environ["NAME"]`,
    /// `os.getenv("NAME")`).
    const PY_READ_MARKERS: [&str; 3] = ["environ.get(", "environ[", "getenv("];

    /// Zieht die `MOSAIC_*`-Namen aus `text`, die an einer LESESTELLE stehen:
    /// der Name muss eine vollstaendige Zeichenkette sein (`"MOSAIC_X"`, nicht
    /// `"MOSAIC_X ist gesetzt, aber ..."`) UND auf derselben Zeile muss VOR
    /// ihm einer der `markers` stehen.
    ///
    /// VERTRAG (die Kehrseite der Zeilen-Regel): ein Leser-Aufruf schreibt den
    /// Namen auf DIESELBE Zeile wie den Aufruf. Ein ueber mehrere Zeilen
    /// umgebrochener Aufruf faellt aus dem Scan -- dann meldet die
    /// Gegenrichtung (`registered_non_dead_knobs_exist_in_code`) den Eintrag
    /// als veraltet, also die sichere Richtung: ein sichtbarer Testfehler,
    /// kein stilles Durchgehen.
    ///
    /// Tokens mit abschliessendem `_` sind Prosa-Praefixe (Zeilenumbruch in
    /// Kommentaren) und werden uebersprungen; Tokens mit dem PRAEFIX
    /// `MOSAIC_TEST_` sind synthetische Test-Env-Vars (OnceLock-Kontaminations-
    /// Schutzmuster, z.B. MOSAIC_TEST_ENV_VALID_28B) und kein Laufzeit-Knopf.
    ///
    /// PRAEFIX, nicht Substring (berichtigt 2026-09-21, par.8h Fund 7): bis dahin
    /// stand hier `contains("_TEST_")`, und dadurch rutschten ECHTE Laufzeit-Knoepfe
    /// durch, sobald `_TEST_` irgendwo im Namen vorkam -- die zwei Testhaken in
    /// `train.py` hiessen `MOSAIC_PAUSE_TEST_...` und `MOSAIC_RESUME_TEST_...` und
    /// waren an beiden Waechtern vorbei. Sie tragen jetzt das Praefix und fallen
    /// damit zu Recht unter die Ausnahme, statt zufaellig.
    fn extract_read_site_tokens(text: &str, markers: &[&str], out: &mut BTreeSet<String>) {
        for line in text.lines() {
            for (pos, _) in line.match_indices("MOSAIC_") {
                if pos == 0 {
                    continue;
                }
                let quote = line.as_bytes()[pos - 1];
                if quote != b'"' && quote != b'\'' {
                    continue;
                }
                let rest = &line[pos..];
                let end = rest
                    .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
                    .unwrap_or(rest.len());
                let token = &rest[..end];
                // Die Zeichenkette muss GENAU der Name sein (naechstes Zeichen
                // ist das schliessende Anfuehrungszeichen) -- sonst ist es
                // Prosa in einer Meldung.
                if rest.as_bytes().get(end) != Some(&quote) {
                    continue;
                }
                if token == "MOSAIC_" || token.ends_with('_') || token.starts_with("MOSAIC_TEST_") {
                    continue;
                }
                let before = &line[..pos - 1];
                if markers.iter().any(|m| before.contains(m)) {
                    out.insert(token.to_string());
                }
            }
        }
    }

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    /// Sammelt die Scan-Menge: engine/src/*.rs (ohne diese Registratur-Datei
    /// selbst, sonst waere die Gegenrichtungs-Pruefung zirkulaer), *.py im
    /// Repo-Root (server.py, self_play.py, train.py, ...), engine/py/.
    ///
    /// A9: `tools/` wird NICHT mehr gescannt. Dort stehen Sonden und
    /// Ketten-Skripte, die Knoepfe SETZEN; ein Setzer in einem Werkzeug ist
    /// kein Beleg dafuer, dass die Engine den Knopf noch liest -- genau diese
    /// Verwechslung hielt die drei Phasen-Knoepfe am Leben.
    fn scan_files() -> Vec<PathBuf> {
        let root = repo_root();
        let mut files = Vec::new();
        collect(&root.join("engine/src"), "rs", true, &mut files);
        collect(&root, "py", false, &mut files);
        collect(&root.join("engine/py"), "py", true, &mut files);
        files.retain(|p| p.file_name().map(|n| n != "knob_registry.rs").unwrap_or(true));
        assert!(!files.is_empty(), "Scan-Menge leer -- Repo-Layout unerwartet?");
        files
    }

    fn collect(dir: &Path, ext: &str, recursive: bool, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                if recursive && p.file_name().map(|n| n != "__pycache__").unwrap_or(false) {
                    collect(&p, ext, true, out);
                }
            } else if p.extension().map(|e| e == ext).unwrap_or(false) {
                out.push(p);
            }
        }
    }

    /// Alle `MOSAIC_*`-Namen, die im gescannten Baum an einer LESESTELLE
    /// stehen (A9, siehe [`extract_read_site_tokens`]). Beide Waechter unten
    /// arbeiten auf DIESER Menge: "im Code" heisst seit 2026-09-11 "wird
    /// gelesen", nicht "wird irgendwo erwaehnt".
    fn scanned_tokens() -> BTreeSet<String> {
        let mut tokens = BTreeSet::new();
        for f in scan_files() {
            let Ok(text) = std::fs::read_to_string(&f) else { continue };
            let markers: &[&str] = if f.extension().map(|e| e == "py").unwrap_or(false) {
                &PY_READ_MARKERS
            } else {
                &RUST_READ_MARKERS
            };
            extract_read_site_tokens(&text, markers, &mut tokens);
        }
        tokens
    }

    /// DER WAECHTER (Auftragspunkt 3): jeder `MOSAIC_*`-Name, den der
    /// Quelltext LIEST, MUSS einen Registratur-Eintrag haben. Ein neuer Knopf
    /// ohne Eintrag laesst diesen Test fehlschlagen -- kein stiller
    /// Knopf-Wildwuchs mehr.
    #[test]
    fn all_mosaic_env_vars_in_code_are_registered() {
        let registered: BTreeSet<&str> = KNOBS.iter().map(|k| k.name).collect();
        let missing: Vec<String> = scanned_tokens()
            .into_iter()
            .filter(|t| !registered.contains(t.as_str()))
            .collect();
        assert!(
            missing.is_empty(),
            "MOSAIC_*-Knoepfe im Code OHNE Registratur-Eintrag (engine/src/knob_registry.rs \
             ergaenzen -- Name, Default, Status, Kurzzweck, Prereg-Verweis): {missing:?}"
        );
    }

    /// Gegenrichtung: ein Registratur-Eintrag mit Status `Aktiv`/`Diagnose`,
    /// dessen Name an KEINER Lesestelle mehr steht, ist veraltet -- entweder
    /// der Knopf wurde entfernt (dann Status auf `Tot` setzen) oder der
    /// Eintrag ist ein Tippfehler. `Tot`/`Geplant` sind per Definition ohne
    /// (Pflicht-)Lesestelle.
    ///
    /// A9 (2026-09-11): "steht im Code" wurde zu "wird gelesen" geschaerft
    /// (siehe [`extract_read_site_tokens`]). Dabei fielen genau die drei
    /// Phasen-Knoepfe heraus, die im selben Zug auf `Tot` gesetzt wurden;
    /// jeder weitere Eintrag, den diese Regel kuenftig aufdeckt, ist ein
    /// echter Fund und kein Fehlalarm.
    #[test]
    fn registered_non_dead_knobs_exist_in_code() {
        let tokens = scanned_tokens();
        let stale: Vec<&str> = KNOBS
            .iter()
            .filter(|k| {
                !matches!(k.status, KnobStatus::Tot | KnobStatus::Geplant) && !tokens.contains(k.name)
            })
            .map(|k| k.name)
            .collect();
        assert!(
            stale.is_empty(),
            "Registratur-Eintraege ohne LESESTELLE im Code (Status auf Tot setzen oder \
             Eintrag korrigieren): {stale:?}"
        );
    }

    /// A9: der geschaerfte Scanner trennt Lesen von Nennen. Ein Setzer, ein
    /// Kommentar und eine Prosa-Meldung duerfen einen Knopf NICHT mehr am
    /// Leben halten.
    #[test]
    fn read_site_scanner_counts_reads_not_mentions() {
        let mut found = BTreeSet::new();
        let rust = r#"
            let a = read_f64_env("MOSAIC_READ_ONE", 0.0);
            let b = read_bool_env_once(&CELL, "MOSAIC_READ_TWO", false);
            let c = std::env::var("MOSAIC_READ_THREE");
            let d = probe_usize("MOSAIC_READ_FOUR", 1);
            std::env::set_var("MOSAIC_ONLY_SET", "1");
            std::env::remove_var("MOSAIC_ONLY_REMOVED");
            // MOSAIC_ONLY_COMMENTED ist nur ein Kommentar.
            eprintln!("MOSAIC_ONLY_PROSA ist gesetzt, aber wirkungslos");
            let e = read_f64_env("MOSAIC_TEST_ENV_SYNTHETIC", 0.0);
        "#;
        extract_read_site_tokens(rust, &RUST_READ_MARKERS, &mut found);
        let py = r#"
            x = os.environ.get("MOSAIC_PY_READ", "")
            y = os.environ['MOSAIC_PY_SUBSCRIPT']
            os.environ["MOSAIC_PY_ONLY_SET"] = "1"
        "#;
        extract_read_site_tokens(py, &PY_READ_MARKERS, &mut found);

        for want in [
            "MOSAIC_READ_ONE",
            "MOSAIC_READ_TWO",
            "MOSAIC_READ_THREE",
            "MOSAIC_READ_FOUR",
            "MOSAIC_PY_READ",
            "MOSAIC_PY_SUBSCRIPT",
        ] {
            assert!(found.contains(want), "{want} ist eine Lesestelle und muss gezaehlt werden");
        }
        for unwanted in [
            "MOSAIC_ONLY_SET",
            "MOSAIC_ONLY_REMOVED",
            "MOSAIC_ONLY_COMMENTED",
            "MOSAIC_ONLY_PROSA",
            "MOSAIC_TEST_ENV_SYNTHETIC",
        ] {
            assert!(!found.contains(unwanted), "{unwanted} ist KEINE Lesestelle");
        }
        // `os.environ["X"] = "1"` ist ein Setzer -- aber `environ[` ist auch
        // der Marker des Lese-Subscripts. Der Fall wird bewusst mitgezaehlt
        // (Python unterscheidet die beiden Formen nicht im Praefix); er ist im
        // Baum nicht vorhanden und waere die harmlose Richtung (ein Knopf
        // gilt als lebendig, statt still zu verschwinden).
        assert!(found.contains("MOSAIC_PY_ONLY_SET"));
    }

    #[test]
    fn knob_table_is_well_formed_and_registry_json_matches() {
        let mut seen = BTreeSet::new();
        for k in KNOBS {
            assert!(k.name.starts_with("MOSAIC_"), "{}: Name ohne MOSAIC_-Praefix", k.name);
            assert!(!k.name.ends_with('_'), "{}: Name endet mit Unterstrich", k.name);
            assert!(seen.insert(k.name), "{}: doppelter Registratur-Eintrag", k.name);
            assert!(!k.purpose.is_empty(), "{}: leerer Kurzzweck", k.name);
            assert!(!k.prereg.is_empty(), "{}: leerer Prereg-Verweis (nutze \"-\")", k.name);
        }
        // --- frueher eigener Test `registry_json_parses_and_matches_table` ---
        {
            let parsed: serde_json::Value = serde_json::from_str(&registry_json()).expect("gueltiges JSON");
            assert_eq!(parsed["count"].as_u64().unwrap() as usize, KNOBS.len());
            let arr = parsed["knobs"].as_array().expect("knobs-Array");
            assert_eq!(arr.len(), KNOBS.len());
            assert_eq!(arr[0]["name"], KNOBS[0].name);
            // Status-Strings sind genau die vier vereinbarten Werte.
            for e in arr {
                let s = e["status"].as_str().unwrap();
                assert!(matches!(s, "aktiv" | "diagnose" | "tot" | "geplant"), "unerwarteter Status {s:?}");
            }
        }
    }

    /// Fixpunkte gegen die Auftrags-Vorgaben: die genannten Diagnose-Knoepfe
    /// sind als `Diagnose` registriert, die bekannten Toten als `Tot`.
    #[test]
    fn mandated_statuses_are_recorded() {
        let by_name = |n: &str| KNOBS.iter().find(|k| k.name == n).unwrap_or_else(|| panic!("{n} fehlt"));
        for n in ["MOSAIC_VOLLE_VERSORGUNG"] {
            assert_eq!(by_name(n).status, KnobStatus::Diagnose, "{n} muss Diagnose sein");
        }
        for n in ["MOSAIC_TORCH_IPC_ENABLED"] {
            assert_eq!(by_name(n).status, KnobStatus::Tot, "{n} muss Tot sein");
        }
    }
}
