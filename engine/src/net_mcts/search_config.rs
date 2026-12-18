//! `SearchConfig` und die Spezifikations-/Umgebungs-Auswertung (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

// ── PREREG_implicit_minimax_backup.md par.1: Implicit-Minimax-Backup-Knopf
// (Baier/Winands). PREREG_agent_encapsulation.md par.3/par.4 (Welle 1, Pilot):
// dieser Knopf ist der ERSTE, der aus dem prozessglobalen OnceLock-Env-Cache
// in die pro-Seite instanziierte `SearchConfig` migriert wurde -- die
// Selektion (`gumbel_select_child`) liest ab jetzt AUSSCHLIESSLICH das
// Config-Feld, kein OnceLock mehr im Suchpfad.

/// Pro-Suche-Kontext von ST (`PREREG_entity_net_tiling.md` par.4i-d): WESSEN
/// Tiling an der Tiling-Grenze aufgezaehlt wird, naemlich das des
/// Wurzelspielers der Suche. Der Baum kennt den Suchenden sonst nicht (ein
/// Knoten traegt nur `player_who_acted`); gesetzt von
/// [`with_tiling_leaf_context`] an der Wurzel der drei Suchtreiber.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TilingLeafCtx {
    /// Wurzelspieler der Suche = Besitzer des aufgezaehlten Tilings.
    pub owner: usize,
}

/// Pro-Suche-Kontext der Variante B (`PREREG_round_transition_search_
/// sampling.md` par.4.2/par.8): der BETRACHTER, aus dessen Sicht der
/// Kuppelstapel am Rundenende-Blatt gemischt wird (Wurzelspieler der Suche),
/// und das SALZ, mit dem der stellungsgebundene Seed verknuepft wird.
///
/// Beides wird EINMAL je Suche an der Wurzel gesetzt und nicht je Blatt --
/// genau das ist die Zusage von par.4.2: die Fuellung haengt an der Stellung,
/// nicht daran, wie viele Blaetter die Suche vorher gesehen hat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoundTransitionLeafCtx {
    /// Wurzelspieler der Suche (`viewer` fuer `determinize_dome_pool`).
    pub viewer: usize,
    /// EINE Zahl aus dem abgeleiteten Such-Strom der Partie.
    pub salt: u64,
}

/// Konfiguration EINER Suchseite (Welle 1 der Agenten-Kapselung). Buendelt
/// Knopfwerte, die frueher prozessglobal galten, aber PRO SEITE
/// unterschiedlich gesetzt werden sollen -- angedockt an die bestehenden
/// Pro-Seite-Objekte (`self_play::NetArenaAgent`/`NetSelfPlayAgent`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SearchConfig {
    /// Mischgewicht `alpha` fuer die Selektions-Q-Beimischung des implizit-
    /// minimax-propagierten Werts (PREREG_implicit_minimax_backup.md par.1,
    /// `mix_q_with_implicit_minimax`). Default `0.0` (keine Beimischung).
    pub implicit_minimax_alpha: f64,
    /// Gewicht des Langreihen-INITIIERUNGS-Additivs am Blattwert
    /// (`PREREG_long_row_payoff.md` par.3/B1). Default `0.0` =
    /// byte-identisches Bestandsverhalten.
    ///
    /// Zielt ausdruecklich auf den ERSTEN Stein in Musterreihe 5/6, nicht
    /// auf Fortschritt darin: par.2a hat gemessen, dass das Netz beim
    /// FORTSETZEN nicht auffaellig schlechter ist als der Heuristik-Lehrer
    /// (Verhaeltnis 0,22 auf beiden Zustandsverteilungen), beim BEGINNEN
    /// dagegen um Faktor ~3 (Policy-Masse 11,5 % gegen 25,2 %, flach ueber
    /// R1-4). Deshalb Stufenfunktion 0->1, kein Rampenterm.
    pub long_row_init_shaping_w: f64,
    /// K1 (`PREREG_saturating_score_utility.md` par.14): Gewicht `c` der
    /// saettigenden, re-zentrierten Margen-Utility am Netz-Blattwert,
    /// `u = c * (2/pi) * atan((x - x0) / b)` mit `x` der Punktemarge des
    /// Blatts (Punkte- minus Gegnerpunkte-Kopf, Punkteeinheiten) und `x0`
    /// derselben Marge an der Wurzel. Default `0.0` = aus, byte-identisches
    /// Bestandsverhalten (der Block wird komplett uebersprungen).
    pub score_utility_c: f64,
    /// Breite `b` der Saettigung in Punkten (par.14.1: Referenzsetzung 20,
    /// Nutzer-Entscheid 2026-09-03). Nur wirksam bei `score_utility_c != 0`.
    pub score_utility_b: f64,
    /// Wurzelmarge `x0` in Punkten, ABSOLUT (Spieler 0 minus Spieler 1),
    /// beim Wurzelaufbau in `build_gumbel_tree`/`build_net_tree` aus dem
    /// Wurzel-Forecast gesetzt (`with_root_margin`) und ueber die Config an
    /// jedes Blatt gereicht -- bewusst KEIN prozessweiter Cache (Regel
    /// "prozessweite Knoepfe: kein Spiegelmatch"). `None` ausserhalb einer
    /// Suche, bei `c == 0` oder wenn das Netz keinen der beiden Koepfe hat;
    /// dann ist der Term aus.
    pub score_utility_root_margin: Option<f64>,
    /// K3 (e), `PREREG_geometric_envelope.md` par.8.2: `C_HULL`, Gewicht des
    /// Huellen-Potentials am Netz-Blattwert (`shift = C_HULL * tanh(w_e(r) *
    /// (H0 - H1))`, Nullsumme, geklammert). Default `0.0` = aus, byte-identisch.
    pub envelope_search_c: f64,
    /// K3 (d), par.8.3: `W_TILE`, Punkte je Zellenkosten-Einheit fuer den
    /// Huellen-Gewinn eines Tiling-Abschlusses in Runde 1-4. Default `0.0` =
    /// Bestandspfad (Netz-Stichentscheid unveraendert).
    pub envelope_tiling_w: f64,
    /// K3-Profil `w_e(Runde 1..5)` (par.8.5: aus der Verlaesslichkeit des
    /// Value-Kopfs je Traeger berechnet, Runde 5 immer 0). Default ist die
    /// gemessene b01-Kurve (`envelope::ENVELOPE_PROFILE_DEFAULT`).
    pub envelope_profile: [f64; 5],
    /// K3 (d), par.8.6 (Nutzer 2026-09-03): `W_VAL`, Punkte je vorhergesagtem
    /// Endpunkt fuer den Value-Anteil im Tiling-Score (Marge aus Punkte- und
    /// Gegnerpunkte-Kopf am Endzustand des Kandidaten, Gewicht `1 - w_e`).
    /// Default `0.0` = aus; bei `> 0` entfaellt der multiplikative
    /// Netz-Stichentscheid. Nur Runde 1-4.
    pub envelope_tiling_value_w: f64,
    /// Projektions-Modus des Such-Terms (e) (par.8.7/8.9): 0 Raster, 1
    /// Musterreihen (K3-P), 2 Erreichbarkeit, 3 Ownership. Seit der
    /// Promotion 2026-09-04 ein Spec-Feld (Pflicht), damit eine Spec das
    /// Suchverhalten VOLLSTAENDIG festlegt; Env-Default `MOSAIC_ENVELOPE_PROJECTED`.
    pub envelope_projection_mode: u8,
    /// K3-F (par.8.14, gebaut 2026-09-06): `w_flush`, Gewicht des
    /// Freiraeum-Bonus fuer gebundene Musterreihen, die die Huelle nicht
    /// mehr bedienen koennen (`envelope::row_can_serve_hull`). Nur in den
    /// Modi 1 und 4 wirksam; `0.0` = aus, bitidentisch. Spec-Pflichtfeld je
    /// Seite (`envelope_flush_w`), Env-Default `MOSAIC_ENVELOPE_FLUSH_W`.
    pub envelope_flush_w: f64,
    /// Huellenform des Such-Terms (e) (par.8.15 Teil B, gebaut 2026-09-06):
    /// 1 = Dreieck wie bisher (Default, bitidentisch), 2 = Dreieck plus die
    /// zweite Zelle der Rasterzeile 6 (LINKS (5,1), RECHTS (5,4); 22 Zellen,
    /// Gesamtkosten 62). Wirkt in ALLEN Projektions-Modi; Tiling-Zweig (d)
    /// und Huellen-Bauer bleiben auf dem Dreieck. Spec-Pflichtfeld je Seite
    /// (`envelope_hull_form`), Env-Default `MOSAIC_ENVELOPE_HULL_FORM`.
    pub envelope_hull_form: u8,
    /// K5 (`PREREG_special_tile_yield.md` par.9, gebaut 2026-09-07): `w_k5`,
    /// Gewicht der Regel "eine Spezialfliese in Reihe 6" in der
    /// K3-P-Projektion -- das noch unbelegte Spezialfeld auf einer
    /// Huellenzelle der Rasterzeile 6 zaehlt als kuenftig belegt, und die
    /// Normalzellen derselben Platte innerhalb der Huelle werden verstaerkt
    /// (`envelope::apply_row6_special_in`). Nur in den Modi 1 und 4
    /// wirksam; `0.0` = aus, bitidentisch. Spec-Pflichtfeld je Seite
    /// (`special_row6_w`), Env-Default `MOSAIC_SPECIAL_ROW6_W`.
    pub special_row6_w: f64,
    /// K3-D (`PREREG_geometric_envelope.md` par.8.9b Baustein 2 / par.12c,
    /// gebaut 2026-09-11): `dead_cell_w`, Gewicht des Abzugs je TOTER
    /// Huellenzelle -- eine Zelle der bestpassenden Huelle, die laut
    /// `column_build::cell_is_completable` nicht mehr erfuellbar ist, zaehlt
    /// `-dead_cell_w * (r + 1) / Gesamtkosten` (56 bzw. 62,
    /// `envelope::dead_hull_mass_in`). Wirkt in ALLEN Projektions-Modi;
    /// `0.0` = aus, bitidentisch. Spec-Feld je Seite (`dead_cell_w`,
    /// OPTIONAL mit Default 0), Env-Default `MOSAIC_DEAD_CELL_W`.
    pub dead_cell_w: f64,
    /// Jokerfeld-Regel (par.12c, gebaut 2026-09-11): `out_wild_w`, Anteil
    /// des Aussen-Abzugs, der fuer Zellen AUSSERHALB der Huelle ENTFAELLT,
    /// die zu einer bereits gelegten Kuppelplatte gehoeren
    /// (`envelope::outside_wild_mass_in`). `0.0` = voller Abzug wie bisher
    /// (bitidentisch), `1.0` = kein Abzug fuer solche Zellen. Wirkt in ALLEN
    /// Projektions-Modi. Spec-Feld je Seite (`out_wild_w`, OPTIONAL mit
    /// Default 0), Env-Default `MOSAIC_OUT_WILD_W`.
    pub out_wild_w: f64,
    /// K4 (`PREREG_round_estimate_leaf_term.md` par.3/par.6a, gebaut
    /// 2026-09-12): `C_est`, Gewicht des Rundenschaetzer-Terms am
    /// Netz-Blattwert (`shift = C_est * tanh((E(0) - E(1)) / B_est(Runde))`,
    /// Nullsumme, geklammert, Runde 5 null). `E` ist
    /// [`round_estimate_points`]. Default `0.0` = aus, bitidentisch (der
    /// Block wird komplett uebersprungen). Spec-Feld je Seite (`round_est_c`,
    /// OPTIONAL mit Default 0), Env-Default `MOSAIC_ROUND_EST_C`.
    pub round_est_c: f64,
    /// K4-Skala `B_est(Runde 1..4)` in Punkten (par.4 Variante (a)). Default
    /// [`ROUND_EST_B_PROFILE_DEFAULT`]. Nur wirksam bei `round_est_c != 0`;
    /// Spec-Feld je Seite (`round_est_b_profile`, OPTIONAL, vier Zahlen > 0),
    /// Env-Default `MOSAIC_ROUND_EST_B_PROFILE`.
    pub round_est_b_profile: [f64; 4],
    /// K6 (`PREREG_special_tile_yield.md` par.13/par.13.1, gebaut
    /// 2026-09-17): `w`, Gewicht des Spezial-Freischaltungs-Fortschritts am
    /// Netz-Blattwert
    /// (`shift = w * (U(0) - U(1)) / SPECIAL_UNLOCK_NORM`, Nullsumme,
    /// geklammert). `U` ist [`crate::scoring::unlock_progress_beta`] --
    /// reine Brettfunktion, kein Netzaufruf und kein Loeser. Default `0.0` =
    /// aus, bitidentisch (der Block wird komplett uebersprungen, es wird
    /// nicht einmal `U` gerechnet). Spec-Feld je Seite (`special_unlock_w`,
    /// OPTIONAL mit Default 0), Env-Default `MOSAIC_SPECIAL_UNLOCK_W`.
    pub special_unlock_w: f64,
    /// K6-Exponent `beta` des Teilkredits `wert_s * (n_s/3)^beta` in
    /// [`crate::scoring::unlock_progress_beta`] (par.13.1). Default
    /// [`SPECIAL_UNLOCK_BETA_DEFAULT`] = 2,0, der Buendelungs-Exponent der
    /// Progress-Familie. Nur wirksam bei `special_unlock_w != 0`; Spec-Feld
    /// je Seite (`special_unlock_beta`, OPTIONAL, >= 0), Env-Default
    /// `MOSAIC_SPECIAL_UNLOCK_BETA`.
    pub special_unlock_beta: f64,
    /// Rueckgabe-Reihenfolge der nicht gewaehlten Kuppelplatten
    /// (`PREREG_dome_return_order.md` par.4, gebaut 2026-09-12): `0` =
    /// Bestand (Ziehreihenfolge, bitidentisch, Default), `1` = netzbewertet
    /// (je Permutation ein Folgezustand, Value-Kopf aus Sicht des
    /// Ruecklegers), `2` = Heuristik "beste Platte nach oben" (ohne Netz).
    /// Wirkt am ENDE der Ziehserie (`self_play.rs::
    /// resolve_and_apply_stack_draw_with`) und im GUI-Default
    /// (`py.rs::apply_dome_stack_choose`), NICHT im Suchbaum
    /// (`game.rs::generate_draw_stack_moves` bleibt bei einem Kandidaten je
    /// (Platte, Slot)). Spec-Feld je Seite (`return_order_mode`, OPTIONAL mit
    /// Default 0), Env-Default `MOSAIC_RETURN_ORDER_MODE`.
    pub return_order_mode: u8,
    /// Startsetzung der Kuppelplatte per SUCHE statt per Handregel
    /// (`PREREG_start_dome_choice.md` par.9c, gebaut 2026-09-12): `0` =
    /// Bestand (`self_play::choose_start_placement`, bitidentisch, Default),
    /// `1` = [`search_start_placement`] -- Wurzel ist die Startsetzung des
    /// Spielers, Kinder sind die legalen Start-Aktionen, Blatt ist der
    /// gewoehnliche Netzwert samt Einhuellenden-Verschiebung.
    ///
    /// Gilt NUR, wo ein NETZ die Zuege macht. Heuristik-Seiten (hv1/hv2, der
    /// eingefrorene Elo-Anker) behalten die Handregel auch bei `1` -- ein
    /// Anker, der sich bewegt, ist keiner (CLAUDE.md, Anker-Invarianz).
    /// Spec-Feld je Seite (`start_by_search`, OPTIONAL mit Default 0),
    /// Env-Default `MOSAIC_START_BY_SEARCH`.
    pub start_by_search: u8,
    /// Fan-out ueber die Reihenfolge der Mondsteine nach einem Sonnenzug
    /// (`PREREG_moon_stack_order.md` par.4, gebaut 2026-09-14): `1` =
    /// Bestand (Default, bitidentisch) -- `build_untried_actions` legt bei
    /// einem SmallFactorySun-Zug mit mindestens 2 Reststeinen ALLE
    /// eindeutigen Permutationen als Kandidaten an
    /// ([`unique_moon_orders`]), Prior = P(Basis) x P(Reihenfolge |
    /// Plackett-Luce ueber die 5 Farb-Scores des Moon-Order-Kopfs). `0` =
    /// nur die kanonische Restreihenfolge, also genau ein Kandidat je
    /// (Farbe, Reihe), wie im Heuristik-Pfad
    /// (`validation.rs::generate_valid_moves`).
    ///
    /// Wirkt NUR in der Baum-Expansion der Netzsuche
    /// ([`node_from_net_outputs`]). Der Aktionsraum bleibt bei
    /// [`NUM_ACTIONS`] (par.6: die Aktions-ID kodiert die Reihenfolge
    /// ohnehin nicht), der Heuristik-Pfad bleibt unberuehrt (kein Fan-out
    /// fuer den Elo-Anker), und die TD-Bootstrap-Rollouts
    /// ([`drafting_action_priors`]) bleiben ebenfalls beim Bestand -- sie
    /// erzeugen Labels, keine Zuege (par.4 nennt als Wirkort die
    /// Expansion).
    ///
    /// `2` (`PREREG_moon_stack_order.md` par.9, Stufe 3, gebaut 2026-09-14)
    /// faechert NICHT auf -- die Kandidatenliste ist Zug fuer Zug die von
    /// `0` -- und laesst NACH der Zugwahl [`moon_order_post_search`] ueber
    /// die Reihenfolge entscheiden, mit
    /// [`SearchConfig::moon_order_search_sims`] Sims JE VARIANTE ueber den
    /// Folgezustand, in dem der GEGNER am Zug ist.
    ///
    /// Spec-Feld je Seite (`moon_order_variants`, OPTIONAL mit Default 1,
    /// damit alle eingefrorenen Specs weiter laden), Env-Default
    /// `MOSAIC_MOON_ORDER_VARIANTS`.
    pub moon_order_variants: u8,
    /// Sim-Budget der Mondstapel-Nachsuche JE VARIANTE
    /// (`PREREG_moon_stack_order.md` par.9). Wirkt AUSSCHLIESSLICH bei
    /// `moon_order_variants == `[`MOON_ORDER_VARIANTS_POST_SEARCH`]; bei `0`
    /// und `1` wird der Wert nie gelesen, der Zweig nie betreten. Begruendung
    /// des Defaults: [`MOON_ORDER_SEARCH_SIMS_DEFAULT`].
    ///
    /// Spec-Feld je Seite (`moon_order_search_sims`, OPTIONAL mit Default
    /// [`MOON_ORDER_SEARCH_SIMS_DEFAULT`]), Env-Default
    /// `MOSAIC_MOON_ORDER_SEARCH_SIMS`.
    pub moon_order_search_sims: u32,
    /// par.11 Weg C3: Budget der Nachsuche mit der Rundenrestlaenge gewichten
    /// (0 = aus/Bestand, 1 = an). Siehe [`moon_order_scale_factor`].
    pub moon_order_search_scale: u32,
    /// Stichentscheid der tau-Zugwahl im Self-Play (`PREREG_asymmetric_
    /// selfplay.md` par.5e1): [`TAU_TIEBREAK_Q_DEFAULT`] = Bestand,
    /// [`TAU_TIEBREAK_Q_VISITS_THEN_Q`], [`TAU_TIEBREAK_Q_SURVIVORS`]. Aendert
    /// nur die gespielte Aktion, nie das Policy-Ziel; die Suche selbst liest das
    /// Feld nicht. Einzige Nebenwirkung von Modus 2: die Wurzelstatistik
    /// [`RootOwnStats`] wird ausgelesen (reines Auslesen, kein RNG, kein Netz).
    ///
    /// Spec-Feld je Seite (`tau_tiebreak_q`, OPTIONAL; fehlt es, gilt der
    /// Env-Default `MOSAIC_TAU_TIEBREAK_Q`, ungesetzt [`TAU_TIEBREAK_Q_DEFAULT`]).
    /// Im Self-Play kann `self_play::tiebreak_side_configs` den Modus je Seite
    /// auf 0 setzen (`MOSAIC_TAU_TIEBREAK_SIDE`).
    pub tau_tiebreak_q: u8,
    /// Variante B des Rundenuebergangs (`PREREG_round_transition_search_
    /// sampling.md` par.9): `0` = aus, Bestand und bitidentisch;
    /// [`ROUND_TRANSITION_LEAF_ON`] = am pseudo-terminalen Blatt der Runden 1-4
    /// wird VOR der Netzbewertung das Tiling beider Seiten exakt aufgeloest und
    /// GENAU EINE Fabrik-Neubefuellung gezogen -- bewertet wird dann der Zustand
    /// NACH dem Uebergang.
    ///
    /// Spec-Feld je Seite (`round_transition_leaf`, OPTIONAL mit Default
    /// [`ROUND_TRANSITION_LEAF_DEFAULT`], damit jede eingefrorene Spec weiter
    /// laedt UND weiter dasselbe tut), Env-Default
    /// `MOSAIC_ROUND_TRANSITION_LEAF`.
    pub round_transition_leaf: u32,
    /// Pro-Suche-Kontext der Variante B, NICHT aus Spec oder Umgebung --
    /// gesetzt von [`with_round_transition_leaf_context`] an der Wurzel jeder
    /// Suche, gleiche Bauform wie [`SearchConfig::score_utility_root_margin`]
    /// (ein aus der Wurzel abgeleiteter Wert, der in der Kopie mitlaeuft).
    /// `None` heisst "kein Kontext" -- dann bleibt das Blatt beim Bestand, auch
    /// wenn der Knopf an ist (kein stiller Halbzustand: die drei Suchtreiber
    /// setzen ihn, siehe dortige Aufrufe).
    pub round_transition_leaf_ctx: Option<RoundTransitionLeafCtx>,
    /// Netz-Stichentscheid im TILING dieser Seite
    /// (`PREREG_round_transition_search_sampling.md` par.16.10, Nutzer
    /// 2026-09-17: "tiling stichentscheid als knopf bauen und im A/B messen"):
    /// [`crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT`] (= 1) ist der
    /// BESTAND, [`crate::tiling_solver::NET_TILING_TIEBREAK_OFF`] schaltet den
    /// Zweig an BEIDEN Lesestellen ab
    /// (`tiling_solver::best_first_step_exact_or_valued_envelope` und
    /// `best_first_step_envelope_valued`), dann entscheiden die exakten Punkte
    /// bzw. der bereinigte Huellen-Score.
    ///
    /// Umgekehrte Polung gegenueber den Nachbarn: `0` ist hier die
    /// Verhaltensaenderung. Spec-Feld je Seite (`net_tiling_tiebreak`,
    /// OPTIONAL mit Default 1, damit jede eingefrorene Spec weiter laedt UND
    /// weiter genau dasselbe tut), Env-Default `MOSAIC_NET_TILING_TIEBREAK`.
    ///
    /// Der Wert wird als PARAMETER bis in den Solver gereicht (ueber
    /// `PlayerLoopConfig`), nicht ueber einen prozessweiten Getter -- sonst
    /// waere das A/B "Champion mit gegen Champion ohne" im selben Prozess nicht
    /// fahrbar.
    pub net_tiling_tiebreak: u32,
    /// E1 (`PREREG_evaluator_pretests.md` par.5a/5b): Einpass-Konsum des
    /// Netz-Blattwerts DIESER SEITE. `false` = Bestand (bitidentisch): je
    /// Blatt zwei Vorwaertspaesse, der zweite auf geflipptem `current_player`,
    /// `other_val` aus ihm. `true` = EIN Vorwaertspass, `other_val = 1 -
    /// mover_val`, kein Batch-2-Aufruf und keine Perspektiven-Divergenz-
    /// Zaehlung (sie waere per Konstruktion 0).
    ///
    /// Wirkt an allen Blattstellen der Netzsuche (`make_node`,
    /// `batched_expand_root_candidates`, Variante-B-Blatt ueber
    /// [`net_leaf_eval_with`]). Die SearchConfig-freien Label-Pfade
    /// ([`net_leaf_eval`]) folgen dem Env-Knopf, nicht diesem Feld. Weichen
    /// beide ab, warnt `self_play::run_net_self_play` beim Start
    /// ([`single_pass_split_warning`], Code-Review 2026-10-02 Befund 22c);
    /// bewusst ohne Verhaltenswechsel.
    ///
    /// Spec-Feld je Seite (`single_pass_other_val`, OPTIONAL, 0 oder 1; fehlt
    /// es, gilt der Env-Default), Env-Default `MOSAIC_SINGLE_PASS_OTHER_VAL`.
    /// Ersetzt die Kompilierzeit-Konstante [`MIRROR_OTHER_VAL`].
    pub single_pass_other_val: bool,
    /// par.12b Stufe 2, Arm S (`PREREG_entity_g3_experiment_plan.md`): Spec-Feld
    /// je Seite (`two_pass_symmetric`, OPTIONAL, 0 oder 1; fehlt es, `false` =
    /// Bestand, bitidentisch). `true`: beide Paesse wie im Bestand, aber die
    /// Blattwerte nullsummen-konsistent gemittelt, `mover = (V_mover + 1 -
    /// V_other) / 2`, `other = 1 - mover`. Mittelungsstelle: im Netz-Blatt
    /// (`make_node`/`node_from_net_outputs`) direkt hinter den Blend-Werten und
    /// VOR `scale_leaf_value_for_round` und den Zustands-Korrekturen; beide
    /// Folgeschritte sind je Spieler affin um 0,5 bzw. nullsummen-additiv, die
    /// Summe 1 bleibt also erhalten (Klammerungen ausgenommen). Ohne zweiten
    /// Pass (Einpass-Blatt, Z-d unterhalb der Tiefe) wirkungslos. Schliesst sich
    /// mit `single_pass_other_val` 1 und `round_transition_leaf` 1 aus
    /// (Spec-Leser). Nur Spec-Feld, kein Env-Knopf.
    pub two_pass_symmetric: bool,
    /// par.12b Stufe 2, Arm Z-d: Spec-Feld je Seite (`two_pass_max_depth`,
    /// OPTIONAL, Ganzzahl >= 0; fehlt es, `None` = unbegrenzt, Bestand). Zwei
    /// Paesse nur fuer Blaetter mit [`node_ply`]-Tiefe <= d, tiefer EIN Pass
    /// (`1 - mover`). TIEFE in Plies = Zahl der Laeufe gleichen Akteurs auf dem
    /// Pfad Wurzel -> Knoten (Wurzel 0, jedes Wurzelkind 1, danach +1 je
    /// Akteurswechsel; Zwischenphasen desselben Spielers wie Kuppelwahl,
    /// Rotation oder Zufallsknoten zaehlen nicht). Schliesst sich mit
    /// `single_pass_other_val` 1 aus (Spec-Leser).
    pub two_pass_max_depth: Option<u32>,
    /// Ast W (`PREREG_entity_search_knobs.md` par.4b, Festlegung 2026-12-13):
    /// Spec-Feld je Seite (`world_check`, OPTIONAL, 0/1/2; fehlt es, 0 = Bestand,
    /// bitidentisch). 1: ist die Wurzel knapp (Delta q der zwei Finalisten der
    /// Basiswelt unter [`SearchConfig::world_check_delta_q`]), werden die zwei
    /// Finalisten in `world_check_worlds` weiteren Welten gesucht und nach dem
    /// Mittel ihrer Q entschieden ([`world_check_select`]). 2: Schattenlauf W0,
    /// jede Suche mit zwei besuchten Finalisten rechnet die Zusatzwelten, gespielt
    /// wird der Zug der Basiswelt; nur der Beleg (`[world_check]`) zaehlt.
    pub world_check: u8,
    /// Ast W: Schwelle fuer Delta q (Spec-Feld `world_check_delta_q`, PFLICHT bei
    /// `world_check` 1, ohne Default bis W0 gelaufen ist; sonst ungenutzt).
    pub world_check_delta_q: Option<f64>,
    /// Ast W: Zahl k der Zusatzwelten (Spec-Feld `world_check_worlds`, Default 2,
    /// registriert par.4b).
    pub world_check_worlds: u32,
    /// Ast W: Sims je Zusatzwelt als Bruchteil der Sims der Basissuche (Spec-Feld
    /// `world_check_sims_frac`, Default 0,5 = "rund main/2", registriert par.4b).
    pub world_check_sims_frac: f64,
    /// Ast W: Knotenarten, an denen `world_check` 1 prueft (Spec-Feld `world_check_node_kinds`,
    /// Liste von Namen wie in `node_kind_net_sims`; fehlt es, `None` = alle). Index =
    /// [`NodeKind::index`]. Der Schatten (2) prueft immer alle (er misst die Kipprate je Art).
    pub world_check_node_kinds: Option<[bool; 5]>,
    /// Runde-5-Schalter DIESER SEITE (`PREREG_r5_net_vs_solver.md` par.2):
    /// `true` = Bestand, der Netzpfad uebergibt die Drafting-Entscheidung in
    /// Runde 5 an den Expectiminimax-Loeser (`round5::choose_action`); `false`
    /// = das Netz sucht in Runde 5 wie in Runde 1-4 (Gumbel, Netz-Blattwert).
    ///
    /// Gelesen an den fuenf Netz-Sucheinstiegen ueber
    /// [`r5_solver_takes_over`]. NICHT betroffen: die Heuristik-Bahn
    /// (`mcts.rs`, Elo-Anker), der eingefrorene `round5_anchor.rs`, das
    /// Tiling in Runde 5 und die TD-Bootstrap-Labels 4->5
    /// (`round5::exact_round5_outcome`).
    ///
    /// Spec-Feld je Seite (`r5_net_solver`, OPTIONAL, 0 oder 1; fehlt es, gilt
    /// der Env-Default), Env-Default `MOSAIC_R5_NET_SOLVER`
    /// ([`crate::round5::net_solver_enabled`]). Umgekehrte Polung: `false` ist
    /// die Verhaltensaenderung.
    pub r5_net_solver: bool,
    /// Runde-5-Loeser DIESER SEITE mit iterativer Vertiefung
    /// (`PREREG_r5_net_vs_solver.md` par.5a, `round5::choose_action_iterative`).
    /// `false` = Bestand (`round5::choose_action`-Rechenweg). Wirkt nur, wenn
    /// [`Self::r5_net_solver`] an ist und Runde 5 laeuft
    /// ([`r5_solver_takes_over`]); gelesen ueber [`r5_solver_action`] und
    /// [`r5_solver_action_and_root_q`].
    ///
    /// Spec-Feld je Seite (`r5_solver_iterative`, OPTIONAL, 0 oder 1 als Zahl;
    /// fehlt es, gilt der Env-Default `MOSAIC_R5_SOLVER_ITERATIVE`,
    /// [`crate::round5::solver_iterative_env`]).
    pub r5_solver_iterative: bool,
    /// Knotenbudget des Runde-5-Loesers DIESER SEITE je Entscheidung
    /// (`PREREG_r5_net_vs_solver.md` par.5a). Gilt fuer beide Bauformen: im
    /// Bestandspfad nur fuer den Knotenzaehler (Not-Deckel bleibt
    /// `round5::TIME_BUDGET`), im iterativen Pfad zusaetzlich fuer den
    /// mitwachsenden Not-Deckel `round5::deadline_for_budget`.
    ///
    /// Spec-Feld je Seite (`r5_solver_node_budget`, OPTIONAL, ganze Zahl
    /// >= 1; fehlt es, gilt der Env-Default `MOSAIC_R5_NODE_BUDGET`, also
    /// [`crate::round5::node_budget`], ohne Variable `round5::NODE_BUDGET` =
    /// 200). Die Label-Pfade (`round5::exact_round5_outcome`) und die
    /// Heuristik-Bahn lesen weiter nur den Env-Wert.
    pub r5_solver_node_budget: u64,
    /// Sim-Zahl der NETZSUCHE DIESER SEITE nur in Runde 5
    /// (`PREREG_r5_net_vs_solver.md` par.5b, Stufen 2E/2E-b/2S). `None` =
    /// Bestand: Runde 5 laeuft mit den Sims der ganzen Partie. `Some(n)`
    /// ersetzt in Runde 5 die BASIS-Sims der Seite (vor `net_effective_sims`,
    /// also mit derselben Aktionszahl-Skalierung wie jede andere Entscheidung).
    ///
    /// Wirkt nur, wenn die Netzsuche Runde 5 tatsaechlich spielt, also bei
    /// `r5_net_solver == false`; bei `true` uebernimmt der Loeser und das Feld
    /// ist wirkungslos. Gelesen ueber [`r5_adjusted_base_sims`] an den beiden
    /// Agenten-Einstiegen (Arena `self_play::net_arena_choose_action`, auch
    /// vom Referee benutzt, und Self-Play `NetSelfPlayAgent::decide`).
    ///
    /// Spec-Feld je Seite (`r5_net_sims`, OPTIONAL, ganze Zahl 1..1000000).
    /// BEWUSST OHNE Env-Knopf: dieselbe Regel wie bei `sims` -- eine zweite,
    /// prozessweite Quelle gaelte fuer beide Seiten und machte das A/B
    /// "Netz @400 in Runde 5 gegen Netz @100" im selben Prozess unmoeglich.
    pub r5_net_sims: Option<u32>,
    /// Sim-Zahl der NETZSUCHE DIESER SEITE je Runde 1-4
    /// (`PREREG_entity_search_generations.md` par.4d, Ast R). `None` =
    /// Bestand: jede Runde laeuft mit den Basis-Sims der Seite. `Some([r1, r2,
    /// r3, r4])` ersetzt in Runde r (Drafting, `round_number` 1..=4) die
    /// BASIS-Sims (vor `net_effective_sims`, also mit derselben
    /// Aktionszahl-Skalierung wie jede andere Entscheidung); die
    /// Startsetzungs-Suche (`start_by_search`) bekommt den Wert von Runde 1.
    /// Runde 5 bleibt unberuehrt (dort gilt [`Self::r5_net_sims`] bzw. die
    /// Basis). Gelesen ueber [`round_adjusted_base_sims`] an denselben
    /// Einstiegen wie `r5_net_sims` und ueber [`start_placement_base_sims`] in
    /// [`search_start_placement`].
    ///
    /// Spec-Feld je Seite (`round_net_sims`, OPTIONAL, Liste mit genau vier
    /// ganzen Zahlen 1..1000000). BEWUSST OHNE Env-Knopf, Begruendung wie bei
    /// `r5_net_sims`.
    pub round_net_sims: Option<[u32; 4]>,
    /// Sim-Zahl der NETZSUCHE DIESER SEITE je KNOTENART in Runde 1-4
    /// (`PREREG_entity_search_generations.md` par.4d, Arm R2). `None` =
    /// Bestand. `Some(s)` ersetzt im Drafting der Runden 1-4 die BASIS-Sims
    /// durch `s.get(node_kind_of(legale Aktionen))` (Zuordnung in
    /// [`node_kind_of`]); die Startsetzungs-Suche bekommt `s.main`. Runde 5
    /// bleibt unberuehrt ([`Self::r5_net_sims`] bzw. die Basis).
    ///
    /// Vorrang vor [`Self::round_net_sims`]: der Spec-Leser lehnt eine Spec mit
    /// BEIDEN Feldern ab; ein in Code gebauter Wert mit beiden nimmt dieses Feld.
    /// Spec-Feld je Seite (`node_kind_net_sims`, OPTIONAL, Objekt mit genau den
    /// fuenf Schluesseln `main`, `rotation`, `moon_order`, `stack_sub`,
    /// `slot_only`, je ganze Zahl 1..1000000). OHNE Env-Knopf, Begruendung wie
    /// bei `r5_net_sims`.
    pub node_kind_net_sims: Option<NodeKindSims>,
    /// Sims-Zuteilung im PCR-BILLIGZWEIG DIESER SEITE
    /// (`PREREG_entity_search_generations.md` par.6b Nachtrag, Sims-Vorstufe
    /// der g2-Erzeugung; Nutzer-Entscheid 2026-12-02). `false` = Bestand: ein
    /// PCR-Billigzug (`pcr_decide_full` == `Some(false)`, im Wert-Schwarm
    /// `--value-only` JEDER echte Entscheid) sucht an jedem Knoten mit
    /// `pcr_cheap_sims`, die Felder `node_kind_net_sims` und `r5_net_sims`
    /// greifen dort nicht. `true`: Zuteilung nach [`pcr_cheap_base_sims`] --
    /// das Billig-Budget ersetzt nur den Hauptentscheid, die Teilknoten und
    /// Runde 5 behalten ihre Spec-Werte. Wirkt NUR im Self-Play-Agenten
    /// (`self_play::NetSelfPlayAgent::decide`), dem einzigen Leser von
    /// `pcr_cheap_sims`; Voll-Suchen, Arena, Lehrer und Startsetzung lesen das
    /// Feld nicht.
    ///
    /// Spec-Feld je Seite (`pcr_cheap_node_kinds`, OPTIONAL, 0 oder 1 als
    /// Zahl). OHNE Env-Knopf, Begruendung wie bei `r5_net_sims`.
    pub pcr_cheap_node_kinds: bool,
    /// Netz-Tiling Stufe S0 DIESER SEITE (`PREREG_entity_search_generations.md`
    /// par.4i). `false` = Bestand. `true`: in Runde 1-4 waehlt die Netzseite den
    /// Tiling-Abschluss per Netzwert ueber ALLE Abschluesse einschliesslich
    /// "aufhoeren mit uebrigen Chips" (`tiling_enumeration::enumerate_tiling_completions`,
    /// Wahl in `self_play::resolve_tiling_step_value_select`); die Bestands-Zweige
    /// von `best_first_step_exact_or_valued_envelope` entscheiden dann nicht
    /// mehr. Runde 5 bleibt Bestand. Wirkt nur auf Pfaden der vereinheitlichten
    /// Spielschleife mit Netz (`PlayerLoopConfig::tiling_value_select`), in
    /// `py.rs::ai_tiling_step` (nur mit geladener Stufen-/Champion-Spec) und im Referee
    /// (`self_play/tiling_config_step.rs`). Spec-Feld je Seite
    /// (`tiling_value_select`, OPTIONAL, 0 oder 1 als Zahl). OHNE Env-Knopf,
    /// Begruendung wie bei `r5_net_sims`.
    pub tiling_value_select: bool,
    /// Netz-Tiling Stufe S1 DIESER SEITE (`PREREG_entity_net_tiling.md`
    /// par.4i-b). `false` = Bestand. `true`: in Runde 1-4 bestimmt die
    /// Netzseite den Tiling-Schritt erst wie bisher (S0 bzw. Bestand); ist er
    /// eine Platzierung, waehlt das Netz die ZELLE per argmax seiner
    /// Policy-Logits ueber die legalen Zell-IDs dieses Schritts
    /// (`self_play::s1_choose_tiling_cell`). Chip- und Endschritte bleiben
    /// unveraendert. Wirkt nur bei Netzen mit Policy-Breite >=
    /// [`TILING_POLICY_MIN_POLICY_WIDTH`] ([`net_supports_tiling_policy`]);
    /// schmalere Netze spielen bitgleich weiter. Nur Pfade der
    /// vereinheitlichten Spielschleife, NICHT `py.rs` und Referee. Spec-Feld je
    /// Seite (`tiling_policy`, OPTIONAL, 0 oder 1 als Zahl), OHNE Env-Knopf.
    pub tiling_policy: bool,
    /// Netz-Tiling Stufe S3 DIESER SEITE (`PREREG_entity_net_tiling.md`
    /// par.4i-h-7): Chip-Prior fuer eine gefuehrte Suche ueber das Tiling.
    /// `false` = Bestand. `true` markiert die Seite als Nutzerin der
    /// Chip-/Aufhoer-IDs 451..466 ([`crate::chip_policy`]); wirkt nur bei Netzen
    /// mit Policy-Breite >= [`CHIP_POLICY_MIN_POLICY_WIDTH`]
    /// ([`net_supports_chip_policy`], Auswertung `chip_policy::chip_prior_net`).
    /// GEBAUT, NICHT VERDRAHTET: kein Spielpfad liest das Feld heute, es ist der
    /// Haken fuer die gefuehrte Suche. Spec-Feld je Seite (`chip_policy_prior`,
    /// OPTIONAL, 0 oder 1 als Zahl), OHNE Env-Knopf.
    pub chip_policy_prior: bool,
    /// Netz-Tiling Stufe S2 DIESER SEITE (`PREREG_entity_net_tiling.md` par.4i,
    /// par.4i-a, Arm g2-b23): Sims der Minisuche im Tiling. `0` = Bestand (aus).
    /// `> 0`: in Runde 1-4 waehlt die Netzseite die ZELLE eines
    /// Platzierungsschritts per Gumbel-Minisuche ueber ALLE legalen Zellen
    /// (`crate::tiling_search`), statt per argmax wie S1; das Policy-Ziel des
    /// Records ist completed-Q. Ob platziert wird, entscheidet weiter S0 bzw.
    /// der Bestand. Wirkt nur mit dem S1-Tor ([`net_supports_tiling_policy`],
    /// Policy-Breite >= 451) und hat dann Vorrang vor `tiling_policy`. Spec-Feld
    /// je Seite (`tiling_search_sims`, OPTIONAL, ganze Zahl 0..=4096), OHNE
    /// Env-Knopf, wie `tiling_policy`.
    pub tiling_search_sims: u32,
    /// Netz-Tiling Stufe SR5 DIESER SEITE (`PREREG_entity_net_tiling.md`
    /// par.4i-c, Bauplan par.4i-f): `false` = Bestand
    /// (`tiling_solver::best_first_step_round5`, Top-400 nach Rundenpunkten).
    /// `true`: in RUNDE 5 waehlt die Seite im Tiling den Abschluss mit dem
    /// hoechsten eigenen ENDSTAND (Rundenpunkte plus Endwertung) unter ALLEN
    /// Abschluessen der Aufzaehlung (`tiling_enumeration`, einschliesslich
    /// "aufhoeren mit uebrigen Chips") und spielt dessen ersten Schritt
    /// (`self_play::resolve_tiling_step_round5_enumeration`). KEIN Netz. Exakt
    /// ist die Wahl nur, solange weder `budget_exhausted` noch `cap_hit` greift;
    /// Gleichstand: der zuerst gefundene Abschluss. Wirkt nur auf Pfaden der
    /// vereinheitlichten Spielschleife (`PlayerLoopConfig`), NICHT in
    /// `py.rs::ai_tiling_step` und im Referee. Spec-Feld je Seite
    /// (`round5_tiling_enumeration`, OPTIONAL, 0 oder 1 als Zahl), OHNE Env-Knopf.
    pub round5_tiling_enumeration: bool,
    /// Netz-Tiling Stufe ST DIESER SEITE (`PREREG_entity_net_tiling.md` par.4i-d,
    /// par.4i-f: Hauptarm ST mit S0-Blatt). `false` = Bestand: jeder Knoten
    /// ausserhalb des Draftings ist Blatt mit EINEM Netzwert auf dem Zustand VOR
    /// dem Tiling. `true`: ein Knoten der Drafting-Suche, an dem das Drafting
    /// endet (Phase Tiling, Runde 1-4), bekommt als Blattwert das MAXIMUM der
    /// Baumbewertung ueber alle Abschluesse des EIGENEN Tilings
    /// (`tiling_enumeration::enumerate_tiling_completions`, einschliesslich
    /// "aufhoeren mit uebrigen Chips"); jeder Abschluss wird wie ein Blatt
    /// bewertet (`node_from_net_outputs`, also mit allen Blatt-Korrekturen der
    /// Suche), die Abschluesse EINES Knotens als Netz-Batch. Eigen = das Tiling
    /// des Wurzelspielers der Suche ([`TilingLeafCtx`]); das des Gegners wird
    /// nicht aufgefaechert und zaehlt nur ueber den Netzwert. Leere Aufzaehlung
    /// oder Budgetbruch: Bestandswert (gezaehlt). Runde 5 bleibt Bestand. Aus,
    /// wenn die Variante B (`round_transition_leaf`) an ist oder ein
    /// Hybrid-Netzpaar sucht. Spec-Feld je Seite (`tiling_leaf_enumeration`,
    /// OPTIONAL, 0 oder 1 als Zahl), OHNE Env-Knopf.
    pub tiling_leaf_enumeration: bool,
    /// H2 (`PREREG_entity_net_tiling.md` par.4i-h-5 "Hebel 2"): ST gilt auch in
    /// Runde 5. Dort wird mit `enumerate_round5_adaptive` aufgezaehlt, der
    /// Abschluss mit dem hoechsten eigenen ENDSTAND gewaehlt (wie SR5) und NUR
    /// dieser mit dem Netz bewertet. Nur zusammen mit `tiling_leaf_enumeration`
    /// 1 gueltig. Spec-Feld je Seite (OPTIONAL, 0 oder 1 als Zahl), OHNE Env-Knopf.
    pub tiling_leaf_round5: bool,
    /// Pro-Suche-Kontext von ST, NICHT aus Spec oder Umgebung (gleiche Bauform
    /// wie [`SearchConfig::round_transition_leaf_ctx`]). `None` heisst kein
    /// Kontext: das Blatt bleibt beim Bestand, auch wenn
    /// `tiling_leaf_enumeration` an ist.
    pub tiling_leaf_ctx: Option<TilingLeafCtx>,
    /// Gewicht der Strafleisten-Korrektur im Netz-Blattwert DIESER SEITE
    /// (`PREREG_entity_search_generations.md` par.4f Arm H2, par.4j
    /// "Rest-Margin und Krueckenabbau"). Formel unveraendert
    /// (`w * tanh(floor_shaping_delta)` bzw. die E2-Form mit
    /// [`floor_shaping_opp_bias`]); nur das `w` kommt jetzt je Seite.
    ///
    /// Spec-Feld je Seite (`floor_shaping_w`, OPTIONAL, endliche Zahl >= 0).
    /// Fehlt es, gilt der Env-Wert [`floor_shaping_weight`]
    /// (`MOSAIC_FLOOR_SHAPING_W`, Default [`FLOOR_SHAPING_WEIGHT`]) -- derselbe
    /// OnceLock-Wert, den der Blattwert vorher direkt las, also bitgleich.
    /// `MOSAIC_FLOOR_SHAPING_OPP_BIAS` bleibt prozessweit (kein Spec-Feld).
    pub floor_shaping_w: f64,
    /// K6 (`PREREG_entity_search_generations.md` par.4, Bauentwurf K6b):
    /// blindes Ziehen als Zufallsknoten im Gumbel-Baum DIESER SEITE. `false` =
    /// Bestand (kein Zweig betreten, kein RNG-Verbrauch). `true`: die Kante
    /// `DrawStackPeek` fuehrt auf einen Zufallsknoten ueber den Typ der NEUEN
    /// obersten Platte, `StopDrawStack` auf einen Zufallsknoten ueber die
    /// Vorderseiten der verdeckten gezogenen Platten (siehe
    /// [`stack_chance_step`]). Spec-Feld je Seite (`stack_chance`, OPTIONAL, 0
    /// oder 1 als Zahl). OHNE Env-Knopf, Begruendung wie bei `r5_net_sims`.
    pub stack_chance: bool,
    /// Lineare Stauchung/Streckung des NETZ-Blattwerts DIESER SEITE je Runde
    /// (`PREREG_entity_value_metric_validation.md` par.7c, Messinstrument der
    /// Kalibrierungs-Arena g2-b66; KEIN Rezept-Knopf). `None` = Bestand: der
    /// Blattpfad steigt in [`scale_leaf_value_for_round`] VOR jeder Rechnung
    /// aus, bitgleich. `Some(s)`: der Netzwert `v` in [0, 1] beider
    /// Perspektiven wird `0,5 + s[r-1] * (v - 0,5)`, auf [0, 1] geklemmt, mit
    /// `r` = Runde des BEWERTETEN Zustands (`state.round_number`), direkt
    /// hinter dem Lesen des Netzwerts und VOR allen Zustands-Korrekturen
    /// (`node_from_net_outputs`).
    ///
    /// Spec-Feld je Seite (`leaf_value_round_scale`, OPTIONAL, genau 5
    /// endliche Zahlen in (0, 4], Runde 1..5). Fehlt es oder sind alle fuenf
    /// genau 1,0, steht hier `None`. OHNE Env-Knopf, Begruendung wie bei
    /// `r5_net_sims`: ein prozessweiter Wert gaelte fuer beide Seiten. Der
    /// prozessweite Knopf `MOSAIC_VALUE_CAL_A/B` bleibt davon unberuehrt.
    ///
    /// NICHT skaliert (siehe par.7c, "Bau"): der zweite Wurzelwert
    /// `win_p_leaf` (Buchhaltung, keine Zugwahl), die Tiling-Wahl S0
    /// (`self_play::value_select_win_prob`: argmax ueber Kandidaten derselben
    /// Runde, eine streng monotone Abbildung aendert ihn nicht) und die
    /// `SearchConfig`-freien Leser von [`net_leaf_eval`] (Labels,
    /// Rueckgabe-Reihenfolge). Mit `round_transition_leaf` 1 lehnt der
    /// Spec-Leser das Feld ab (dieser Blattpfad ist nicht skaliert).
    ///
    /// Wirkstelle genauer (`node_from_net_outputs`): skaliert wird der Wert
    /// NACH [`blended_leaf_win_prob`], mit `points_utility_w` ungleich 0 also
    /// EINSCHLIESSLICH des Punkteanteils. Die
    /// Zustands-Korrekturen der Kette `shape_leaf` laufen danach und bleiben
    /// unskaliert (u.a. `score_utility_c`, Floor-Shaping, das Huellen-Potential
    /// `envelope_search_c`, `round_est_c`, `special_unlock_w`); bei s < 1
    /// steigt ihr relatives Gewicht gegen den Netzwert. Mit `r5_net_solver` an
    /// gibt jeder Netz-Sucheinstieg den Drafting-Zug in Runde 5 an den Loeser
    /// ab ([`r5_solver_takes_over`]), und Blaetter einer Suche in Runde 1-4
    /// bleiben in ihrer Runde (Blatt = Phase nicht mehr Drafting); der fuenfte
    /// Faktor ist dann wirkungslos.
    pub leaf_value_round_scale: Option<[f64; 5]>,
    /// Teilbaum-Wiederverwendung DIESER SEITE zwischen ihren Zuegen
    /// (`PREREG_tree_reuse.md` par.2, ENTWURF 2026-10-05, ungebaut). `false` =
    /// Bestand: jede Suche baut ihren Baum frisch, und dieser Wert wird von
    /// keinem Suchpfad gelesen. `true` wirkt NUR im Arena-Agenten
    /// (`self_play::NetArenaAgent`, Einstieg [`net_search_drafting_action_reuse`]);
    /// Self-Play-Erzeugung, Referee/GUI und die Record-Einstiege lesen das Feld
    /// nicht (par.5 Punkt 1 offen).
    ///
    /// Spec-Feld je Seite (`tree_reuse`, OPTIONAL, 0 oder 1 als Zahl; fehlt es,
    /// gilt der Env-Default `MOSAIC_TREE_REUSE`, [`read_tree_reuse_env`]) --
    /// dasselbe Muster wie [`Self::r5_net_solver`].
    pub tree_reuse: bool,
    /// Teilbaum-Wiederverwendung auch in Runde 5 (`PREREG_tree_reuse.md` par.2,
    /// par.5.4 ENTSCHIEDEN 2026-10-06, ENTWURF, ungebaut). Wirkt NUR bei
    /// `tree_reuse == true`: `true` (Default) = Runde 5 wird mitgenommen, `false`
    /// = Runde 5 sucht frisch und haelt keinen Baum (Ausschluss ueber
    /// `round5::applies` in [`net_search_drafting_action_reuse`]). Der
    /// Runde-5-Loeser (`r5_solver_takes_over`) bleibt in beiden Faellen
    /// ausgeschlossen.
    ///
    /// Spec-Feld je Seite (`tree_reuse_round5`, OPTIONAL, 0 oder 1 als Zahl;
    /// fehlt es, gilt der Env-Default `MOSAIC_TREE_REUSE_ROUND5`,
    /// [`read_tree_reuse_round5_env`], ohne Variable 1).
    pub tree_reuse_round5: bool,
    /// Heuristik-Variante DIESER SEITE (`hv1` oder `hv3`), aus dem
    /// Spec-Pflichtfeld `heuristik_variante`.
    ///
    /// Gelesen wird sie ausschliesslich auf den HEURISTIK-Pfaden des Referees
    /// (`referee.rs::choose_heuristic_drafting_action_json`/
    /// `choose_tiling_step_json`/`choose_start_placement_json`) -- die
    /// Netz-Suche hat keine Heuristik-Bewertung. Das ist der ganze Punkt der
    /// Kapselung: am 2026-08-26 hat ein vom Aufrufer vergessenes
    /// `--heuristik-variante` einen falschen Befund erzeugt; ein Artefakt, das
    /// sich selbst beschreibt, kann so nicht mehr falsch gespielt werden.
    ///
    /// Default (`from_env`, `search_config_off`) ist `Hv1` -- der Elo-Anker.
    pub heuristic_variant: crate::mcts::HeuristicVariant,

    // -- Stilmittel der Schwierigkeitsstufen (Schritt 1b) -----------------
    //
    // PREREG_difficulty_levels.md par.4.2 und par.12c Bauplan Weg A: eine
    // Stufe ist eine Spec-Datei, die GUI und Arena GLEICH lesen. Dafuer
    // muessen die Stilmittel Felder der Spec werden statt Parameter des
    // Suchaufrufs und Env-Knoepfe der Self-Play-Schleife.
    //
    // ALLE sechs sind OPTIONAL mit bestandserhaltendem Default -- dieselbe
    // Begruendung wie bei `dead_cell_w`/`round_est_c` weiter oben: die
    // eingefrorenen Artefakt-Specs und die lebenden `models/*.spec.json`
    // tragen sie nicht, und mit dem Default beschreibt eine Spec ohne sie
    // bitgenau das Verhalten, das sie schon immer beschrieben hat.
    //
    // NOCH NICHT VERDRAHTET (Schritt 1c): die Felder werden gelesen, aber von
    // den Suchaufrufen noch nicht benutzt -- `root_noise` und `sims` sind dort
    // weiter Parameter, Temperatur und Weg C leben weiter in der
    // Self-Play-Schleife. Schritt 1b ist bewusst davon getrennt, weil er fuer
    // sich bestandserhaltend ist: die Netz-Paritaets-Fixture darf sich danach
    // NICHT aendern.
    /// Simulationszahl DIESER Stufe. `None` = nicht gesetzt, der Aufrufer
    /// entscheidet wie bisher. Bewusst `Option` statt einer 0 als Sentinel:
    /// null Simulationen ist kein sinnvoller Wert, und ein Sentinel verdeckte
    /// den Unterschied zwischen "nicht gesetzt" und "gesetzt".
    pub sims: Option<u32>,
    /// Wurzelrauschen DIESER Stufe. `None` = nicht gesetzt, der Aufrufer
    /// entscheidet (die GUI ruft heute `false`).
    pub root_noise: Option<bool>,
    /// Temperatur-MODUS der Zugwahl, kein Faktor: 0 = rohe Besuchszahlen
    /// (bitidentisch), 1 = Staffel wie im Heuristik-Pfad, 2 = glatte Form.
    /// Env-Default ueber [`action_temp_mode`]. Achtung: "argmax" ist NICHT
    /// der Wert 0 dieses Feldes, sondern das Feld darunter -- die beiden
    /// Regler sitzen an verschiedenen Stellen (par.12c).
    pub action_temp: u8,
    /// Ab diesem Halbzug argmax statt Besuchs-Sampling; 0 = aus.
    /// Env-Default ueber [`tau_argmax_from_move`].
    pub tau_argmax_from_move: u32,
    /// Weg C: Wahrscheinlichkeit je Partie, dass GENAU EIN Drafting-Zug von
    /// der Suche abweicht; 0.0 = aus, dann wird keine einzige Zusatz-
    /// Zufallszahl gezogen. Env-Default ueber `self_play::deviate_prob`.
    pub deviate_prob: f64,
    /// Weg C: wie viele legale Aktionen an der Abweichungsstelle gezogen
    /// werden. Default 6, nicht 0 -- wirkt nur bei `deviate_prob > 0`.
    /// Env-Default ueber `self_play::deviate_candidates`.
    pub deviate_candidates: u32,

    /// Klasse W, Zufallsknoten im Baum (`PREREG_asymmetric_selfplay.md`
    /// par.3b): Spielerindex der Wuerfel-Seite dieser Partie. `Some(d)`: an
    /// JEDEM Knoten (auch der Wurzel), an dem `d` zieht und
    /// `self_play::dome_dice_open_state` gilt, fallen alle Plattenaktionen zu
    /// EINER Kante "Platte legen" zusammen ([`build_untried_actions_dice`]),
    /// darunter ein Zufallsknoten, der je Besuch neu wuerfelt
    /// ([`dice_chance_step`]). `None` = Bestand, Zeile fuer Zeile. Gesetzt NUR
    /// von der Self-Play-Erzeugung (`self_play::side_search_configs`) fuer
    /// ALLE Suchen einer W-Partie; kein Spec-Feld, kein eigener Env-Knopf (der
    /// Erzeugungsknopf heisst `MOSAIC_DOME_DICE`).
    pub dome_dice_side: Option<usize>,
    /// Klasse W, Eroeffnungs-Wuerfel (`PREREG_asymmetric_selfplay.md` par.5d):
    /// letzte Runde der Wuerfelphase. Die Zusammenfassung zur Plattenkante gilt
    /// nur an Knoten mit `round_number <= Grenze` (Regel
    /// `self_play::in_dome_dice_phase`, ueber `dome_dice_open_state`); danach
    /// zieht die W-Seite auch im Baum normal. `None` = keine Grenze (Bestand,
    /// alle Plattenrunden). Gesetzt NUR von der Erzeugung
    /// (`self_play::side_search_configs`, Knopf `MOSAIC_DOME_DICE_LAST_ROUND`),
    /// zusammen mit [`Self::dome_dice_side`]; kein Spec-Feld.
    pub dome_dice_last_round: Option<u32>,
}

impl SearchConfig {
    /// Laeuft das Blatt mit Tiefe `ply` (siehe [`SearchConfig::two_pass_max_depth`]) mit
    /// EINEM Vorwaertspass? Bestand (`two_pass_max_depth` None): genau
    /// `single_pass_other_val`. Mit Z-d: zusaetzlich jedes Blatt tiefer als d.
    pub(crate) fn single_pass_at(&self, ply: u32) -> bool {
        self.single_pass_other_val || self.two_pass_max_depth.is_some_and(|d| ply > d)
    }

    /// Liest den heutigen Env-Knopf `MOSAIC_IMPLICIT_MINIMAX_A` (dieselbe
    /// Parse-Regel wie der fruehere OnceLock-Getter: `read_f64_env`,
    /// Default `0.0`).
    ///
    /// WICHTIG -- Unterschied zum fruaheren `implicit_minimax_alpha()`-
    /// Getter: dessen OnceLock-Cache war VERHALTENSTEIL, nicht nur
    /// Performance-Optimierung -- einmal initialisiert, blieb der Wert fuer
    /// den Rest des PROZESSES fix, selbst wenn zwei Seiten (Netz-vs-Netz)
    /// unterschiedliche Werte haben sollten -- genau das war Anlass 2 in
    /// PREREG_agent_encapsulation.md par.1 (Knopf nicht Netz-gegen-Netz
    /// messbar). `from_env()` cacht dagegen NICHTS und liest bei JEDEM
    /// Aufruf frisch aus der Umgebung. Das ist unproblematisch, weil diese
    /// Funktion je Partie-Einstieg (Agent-Konstruktion) GENAU EINMAL
    /// aufgerufen wird, nicht pro Suchknoten -- ein `Default`-Trait-Impl,
    /// das intern `from_env()` aufriefe, waere dagegen FALSCH: es wuerde den
    /// Eindruck erwecken, `SearchConfig::default()` sei ein reiner,
    /// env-unabhaengiger Wert.
    pub fn from_env() -> Self {
        Self {
            implicit_minimax_alpha: read_f64_env("MOSAIC_IMPLICIT_MINIMAX_A", 0.0),
            long_row_init_shaping_w: read_f64_env("MOSAIC_LONG_ROW_INIT_W", 0.0),
            score_utility_c: read_f64_env("MOSAIC_SCORE_UTILITY_C", 0.0),
            // A3: nicht-positive/nicht-endliche Werte -> Default plus einmalige
            // Warnung (siehe `sanitized_score_utility_b`).
            score_utility_b: sanitized_score_utility_b(read_f64_env(
                "MOSAIC_SCORE_UTILITY_B",
                SCORE_UTILITY_B_DEFAULT,
            )),
            score_utility_root_margin: None,
            envelope_search_c: read_f64_env("MOSAIC_ENVELOPE_SEARCH_C", 0.0),
            envelope_tiling_w: read_f64_env("MOSAIC_ENVELOPE_TILING_W", 0.0),
            envelope_profile: read_envelope_profile_env(),
            envelope_tiling_value_w: read_f64_env("MOSAIC_ENVELOPE_TILING_VALUE_W", 0.0),
            envelope_projection_mode: crate::envelope::projection_mode(),
            envelope_flush_w: crate::envelope::flush_weight(),
            envelope_hull_form: crate::envelope::hull_form(),
            special_row6_w: crate::envelope::special_row6_weight(),
            dead_cell_w: crate::envelope::dead_cell_weight(),
            out_wild_w: crate::envelope::out_wild_weight(),
            round_est_c: read_f64_env("MOSAIC_ROUND_EST_C", 0.0),
            round_est_b_profile: read_round_est_b_profile_env(),
            special_unlock_w: read_f64_env("MOSAIC_SPECIAL_UNLOCK_W", 0.0),
            special_unlock_beta: read_special_unlock_beta_env(),
            return_order_mode: read_return_order_mode_env(),
            start_by_search: read_start_by_search_env(),
            moon_order_variants: read_moon_order_variants_env(),
            moon_order_search_sims: read_moon_order_search_sims_env(),
            moon_order_search_scale: read_moon_order_search_scale_env(),
            tau_tiebreak_q: read_tau_tiebreak_q_env(),
            round_transition_leaf: read_round_transition_leaf_env(),
            // Kein Env-Knopf und kein Spec-Feld: der Kontext entsteht erst an
            // der Wurzel einer Suche (`with_round_transition_leaf_context`).
            round_transition_leaf_ctx: None,
            net_tiling_tiebreak: read_net_tiling_tiebreak_env(),
            single_pass_other_val: single_pass_other_val_env(),
            two_pass_symmetric: false,
            two_pass_max_depth: None,
            world_check: WORLD_CHECK_OFF,
            world_check_delta_q: None,
            world_check_worlds: WORLD_CHECK_WORLDS_DEFAULT,
            world_check_sims_frac: WORLD_CHECK_SIMS_FRAC_DEFAULT,
            world_check_node_kinds: None,
            r5_net_solver: crate::round5::net_solver_enabled(),
            r5_solver_iterative: crate::round5::solver_iterative_env(),
            r5_solver_node_budget: crate::round5::node_budget(),
            // KEIN Env-Knopf (par.5b): nur ueber das Spec-Feld, sonst Bestand.
            r5_net_sims: None,
            // KEIN Env-Knopf (par.4d): nur ueber das Spec-Feld, sonst Bestand.
            round_net_sims: None,
            // KEIN Env-Knopf (par.4d Arm R2): nur ueber das Spec-Feld.
            node_kind_net_sims: None,
            // KEIN Env-Knopf (par.6b Nachtrag): nur ueber das Spec-Feld.
            pcr_cheap_node_kinds: false,
            // KEIN Env-Knopf (par.4i S0): nur ueber das Spec-Feld.
            tiling_value_select: false,
            // KEIN Env-Knopf (par.4i-b S1): nur ueber das Spec-Feld.
            tiling_policy: false,
            // KEIN Env-Knopf (par.4i-h-7 S3): nur ueber das Spec-Feld.
            chip_policy_prior: false,
            // KEIN Env-Knopf (par.4i S2): nur ueber das Spec-Feld.
            tiling_search_sims: 0,
            // KEIN Env-Knopf (par.4i-c SR5): nur ueber das Spec-Feld.
            round5_tiling_enumeration: false,
            // KEIN Env-Knopf (par.4i-d ST): nur ueber das Spec-Feld.
            tiling_leaf_enumeration: false,
            tiling_leaf_round5: false,
            tiling_leaf_ctx: None,
            // par.4f Arm H2: Env-Wert wie bisher im Blattwert gelesen.
            floor_shaping_w: floor_shaping_weight(),
            // KEIN Env-Knopf (par.4 K6b): nur ueber das Spec-Feld.
            stack_chance: false,
            // KEIN Env-Knopf (Kalibrierungs-Arena par.7c): nur ueber das Spec-Feld.
            leaf_value_round_scale: None,
            tree_reuse: read_tree_reuse_env(),
            tree_reuse_round5: read_tree_reuse_round5_env(),
            // KEIN Env-Knopf: die Variante kommt aus der Spec oder gar nicht.
            // Ein prozessweiter Schalter waere fuer eine Partie hv1 GEGEN hv3
            // unbrauchbar -- er gaelte fuer beide Seiten oder fuer keine.
            heuristic_variant: crate::mcts::HeuristicVariant::Hv1,
            // Stilmittel (Schritt 1b): `sims` und `root_noise` haben keinen
            // Env-Knopf -- sie sind heute Parameter des Suchaufrufs und bleiben
            // hier `None`, so wie `heuristic_variant` hart auf `Hv1` steht. Die
            // vier anderen erben ihren heutigen Env-Default ueber die
            // bestehenden Getter, damit `from_env` weiter genau das
            // beschreibt, was der Prozess ohne Spec tut.
            sims: None,
            root_noise: None,
            action_temp: action_temp_mode(),
            tau_argmax_from_move: tau_argmax_from_move().unwrap_or(0) as u32,
            deviate_prob: crate::self_play::deviate_prob(),
            deviate_candidates: crate::self_play::deviate_candidates() as u32,
            // Klasse W (par.3b): ebenso nur von der Erzeugung gesetzt.
            dome_dice_side: None,
            dome_dice_last_round: None,
        }
    }

    /// Laedt eine Spec-Datei (`models/<name>.spec.json`,
    /// PREREG_agent_encapsulation.md par.6a Entscheid 2). Schema Welle 1:
    /// `{"implicit_minimax_alpha": <Zahl>}` -- GENAU dieses eine Feld, PFLICHT
    /// (kein Default-Fallback auf die Umgebung: eine Spec-Datei soll das
    /// Suchverhalten VOLLSTAENDIG und reproduzierbar festlegen). Unbekannte
    /// Felder sind ein HARTER FEHLER (kein stilles Ignorieren -- sonst
    /// maskiert ein Tippfehler eine ganze Messung).
    pub fn from_spec_file(path: &str) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("Spec-Datei {path} nicht lesbar: {e}"))?;
        let value: Value = serde_json::from_str(&text)
            .map_err(|e| format!("Spec-Datei {path}: ungueltiges JSON: {e}"))?;
        let obj = value
            .as_object()
            .ok_or_else(|| format!("Spec-Datei {path}: JSON-Wurzel muss ein Objekt sein"))?;
        const KNOWN_FIELDS: &[&str] = &[
            "implicit_minimax_alpha",
            "long_row_init_shaping_w",
            "score_utility_c",
            "score_utility_b",
            "envelope_search_c",
            "envelope_tiling_w",
            "envelope_profile",
            "envelope_tiling_value_w",
            "envelope_projection_mode",
            "envelope_flush_w",
            "envelope_hull_form",
            "special_row6_w",
            "dead_cell_w",
            "out_wild_w",
            "round_est_c",
            "round_est_b_profile",
            "special_unlock_w",
            "special_unlock_beta",
            "return_order_mode",
            "start_by_search",
            "moon_order_variants",
            "moon_order_search_sims",
            "moon_order_search_scale",
            // PREREG_asymmetric_selfplay.md par.5e1: Stichentscheid der tau-Zugwahl.
            "tau_tiebreak_q",
            "round_transition_leaf",
            "net_tiling_tiebreak",
            "single_pass_other_val",
            // PREREG_entity_g3_experiment_plan.md par.12b Stufe 2: zweiter Pass symmetrisch / nur bis Tiefe d.
            "two_pass_symmetric",
            "two_pass_max_depth",
            // PREREG_entity_search_knobs.md par.4b: Ast W.
            "world_check",
            "world_check_delta_q",
            "world_check_worlds",
            "world_check_sims_frac",
            "world_check_node_kinds",
            "r5_net_solver",
            "r5_solver_iterative",
            "r5_solver_node_budget",
            // PREREG_r5_net_vs_solver.md par.5b: Netz-Sims nur in Runde 5.
            "r5_net_sims",
            // PREREG_entity_search_generations.md par.4d: Netz-Sims je Runde 1-4.
            "round_net_sims",
            // PREREG_entity_search_generations.md par.4d Arm R2: Netz-Sims je Knotenart.
            "node_kind_net_sims",
            // PREREG_entity_search_generations.md par.6b Nachtrag: Knotenart-Sims im PCR-Billigzweig.
            "pcr_cheap_node_kinds",
            // PREREG_entity_search_generations.md par.4i S0: Tiling-Abschluss per Netzwert.
            "tiling_value_select",
            // PREREG_entity_net_tiling.md par.4i-b S1: Zellwahl per Netz-Policy.
            "tiling_policy",
            // PREREG_entity_net_tiling.md par.4i-h-7 S3: Chip-Prior der gefuehrten Tiling-Suche.
            "chip_policy_prior",
            // PREREG_entity_net_tiling.md par.4i S2: Sims der Tiling-Minisuche.
            "tiling_search_sims",
            // PREREG_entity_net_tiling.md par.4i-c SR5: Runde-5-Tiling per Abschluss-Aufzaehlung.
            "round5_tiling_enumeration",
            // PREREG_entity_net_tiling.md par.4i-d ST: Drafting-Suche zaehlt das eigene Tiling auf.
            "tiling_leaf_enumeration",
            // PREREG_entity_net_tiling.md par.4i-h-5 H2: ST auch in Runde 5.
            "tiling_leaf_round5",
            // PREREG_entity_search_generations.md par.4f Arm H2: Strafleisten-Gewicht je Seite.
            "floor_shaping_w",
            // PREREG_entity_search_generations.md par.4 K6b: Zufallsknoten blindes Ziehen.
            "stack_chance",
            // PREREG_entity_value_metric_validation.md par.7c: Blattwert-Skala je Runde.
            "leaf_value_round_scale",
            // PREREG_tree_reuse.md par.2: Teilbaum-Wiederverwendung je Seite.
            "tree_reuse",
            // PREREG_tree_reuse.md par.2/par.5.4: Runde 5 im Reuse mitnehmen (Default an).
            "tree_reuse_round5",
            "heuristik_variante",
            // Stilmittel der Stufen (Schritt 1b, par.4.2).
            "sims",
            "root_noise",
            "action_temp",
            "tau_argmax_from_move",
            "deviate_prob",
            "deviate_candidates",
        ];
        for key in obj.keys() {
            if !KNOWN_FIELDS.contains(&key.as_str()) {
                return Err(format!(
                    "Spec-Datei {path}: unbekanntes Feld '{key}' (bekannt: {KNOWN_FIELDS:?})"
                ));
            }
        }
        let get_required = |name: &str| -> Result<f64, String> {
            obj.get(name)
                .ok_or_else(|| format!("Spec-Datei {path}: Feld '{name}' fehlt"))?
                .as_f64()
                .ok_or_else(|| format!("Spec-Datei {path}: '{name}' ist keine Zahl"))
        };
        // Beide Felder PFLICHT (Welle-1-Regel beibehalten: eine Spec-Datei legt
        // das Suchverhalten VOLLSTAENDIG fest, kein stiller Default). Folge und
        // bewusst so gewollt: eine Spec aus der Welle-1-Aera (nur
        // `implicit_minimax_alpha`) wird von DIESEM Wheel hart abgelehnt. Das
        // ist die richtige Fehlermeldung -- ein eingefrorenes Artefakt gehoert
        // auf seinem EIGENEN, mitgelieferten Wheel gefahren
        // (`models/frozen_champions/<name>/mosaic_rust_*.whl`), nicht auf einem
        // neueren; ein stiller Default wuerde genau diesen Fehler maskieren und
        // die "beweisbar identisch"-Zusage aushebeln.
        let implicit_minimax_alpha = get_required("implicit_minimax_alpha")?;
        let long_row_init_shaping_w = get_required("long_row_init_shaping_w")?;
        // K1 (PREREG_saturating_score_utility.md par.14): dieselbe Pflicht-
        // Regel. Eine Spec aus der Zeit vor K1 wird damit abgelehnt -- das
        // ist gewollt (siehe oben: eingefrorene Artefakte laufen auf ihrem
        // mitgelieferten Wheel); die lebenden `models/*.spec.json` tragen die
        // beiden Felder seit dem K1-Bau.
        let score_utility_c = get_required("score_utility_c")?;
        let score_utility_b = get_required("score_utility_b")?;
        // A3 (PREREG_code_cleanup_closeout.md par.3 Punkt 3): Bereichspruefung
        // wie bei `envelope_flush_w`/`special_row6_w` darunter. `b` ist der
        // Nenner in `atan((x - x0) / b)`: 0 macht den Term zur
        // Vorzeichenfunktion (NaN bei x == x0), negativ dreht sein Vorzeichen.
        // `!(x > 0.0)` faengt auch NaN.
        if !(score_utility_b > 0.0) {
            return Err(format!(
                "Spec-Datei {path}: 'score_utility_b' muss > 0 sein, ist {score_utility_b}"
            ));
        }
        // K3 (PREREG_geometric_envelope.md par.8): dieselbe Pflicht-Regel;
        // das Profil als Feld mit GENAU fuenf Zahlen (Runde 1..5).
        let envelope_search_c = get_required("envelope_search_c")?;
        let envelope_tiling_w = get_required("envelope_tiling_w")?;
        let envelope_tiling_value_w = get_required("envelope_tiling_value_w")?;
        let envelope_projection_mode = {
            let v = get_required("envelope_projection_mode")?;
            let max = f64::from(crate::envelope::PROJECTION_MODE_MAX);
            if v.fract() != 0.0 || !(0.0..=max).contains(&v) {
                return Err(format!(
                    "Spec-Datei {path}: 'envelope_projection_mode' muss eine ganze Zahl 0..{max} sein \
                     (0 Raster, 1 K3-P, 2 K3-R, 3 K3-O, 4 K3-P2), ist {v}"
                ));
            }
            v as u8
        };
        // K3-F (par.8.14): dieselbe Pflicht-Regel wie die Felder darueber. Die
        // lebenden models/*.spec.json tragen das Feld seit dem K3-F-Bau; aeltere
        // Wheels lehnen es als unbekanntes Feld ab (gewollt, siehe oben).
        let envelope_flush_w = get_required("envelope_flush_w")?;
        if !(envelope_flush_w >= 0.0) {
            return Err(format!(
                "Spec-Datei {path}: 'envelope_flush_w' muss >= 0 sein, ist {envelope_flush_w}"
            ));
        }
        // K3 par.8.15 Teil B (Huellenform): dieselbe Pflicht-Regel; gueltig sind
        // 1 (Dreieck, Bestand) und 2 (plus zweite Zelle der Zeile 6).
        let envelope_hull_form = {
            let v = get_required("envelope_hull_form")?;
            let max = f64::from(crate::envelope::HULL_FORM_MAX);
            if v.fract() != 0.0 || !(1.0..=max).contains(&v) {
                return Err(format!(
                    "Spec-Datei {path}: 'envelope_hull_form' muss eine ganze Zahl 1..{max} sein \
                     (1 Dreieck, 2 Dreieck plus zweite Zelle der Zeile 6), ist {v}"
                ));
            }
            v as u8
        };
        // K5 (PREREG_special_tile_yield.md par.9): dieselbe Pflicht-Regel wie
        // die Felder darueber; negatives Gewicht waere sinnlos (die Regel
        // wuerde das Spezialfeld dann meiden).
        let special_row6_w = get_required("special_row6_w")?;
        if !(special_row6_w >= 0.0) {
            return Err(format!(
                "Spec-Datei {path}: 'special_row6_w' muss >= 0 sein, ist {special_row6_w}"
            ));
        }
        // K3-D und Jokerfeld-Regel (PREREG_geometric_envelope.md par.12c):
        // die beiden EINZIGEN Spec-Felder mit Default -- sie sind OPTIONAL,
        // wo alle Felder darueber PFLICHT sind. Der Grund ist nicht Bequem-
        // lichkeit, sondern die Richtung der Vertragsbindung: die Pflicht
        // sichert, dass eine Spec das Suchverhalten vollstaendig festlegt;
        // ein fehlendes Pflichtfeld ist deshalb ein harter Fehler, weil man
        // dem alten Artefakt sonst still ein neues Verhalten unterschoebe.
        // Genau das kann hier NICHT passieren: der Default ist 0, und bei 0
        // wird der Zweig in `envelope::search_shift_state` gar nicht
        // betreten -- die Spec ohne diese Felder beschreibt bitgenau das
        // Verhalten, das sie schon immer beschrieben hat. Die Alternative
        // (Pflicht) haette die eingefrorenen Artefakte
        // (`models/frozen_champions/*/spec.json`,
        // `models/frozen_heuristics/*/spec.json`) und die lebenden
        // `models/*.spec.json` auf DIESEM Wheel unlesbar gemacht, obwohl sie
        // inhaltlich vollstaendig sind. Wird einer der beiden Knoepfe je
        // Rezeptbestandteil, wandert er per `tools/spec_add_field.py` in die
        // lebenden Specs und kann dann auf Pflicht hochgestuft werden.
        let get_optional_non_negative = |name: &str, default: f64| -> Result<f64, String> {
            let Some(v) = obj.get(name) else { return Ok(default) };
            let v = v
                .as_f64()
                .ok_or_else(|| format!("Spec-Datei {path}: '{name}' ist keine Zahl"))?;
            if !(v >= 0.0) {
                return Err(format!("Spec-Datei {path}: '{name}' muss >= 0 sein, ist {v}"));
            }
            Ok(v)
        };
        let dead_cell_w = get_optional_non_negative("dead_cell_w", 0.0)?;
        let out_wild_w = get_optional_non_negative("out_wild_w", 0.0)?;
        // K4 (PREREG_round_estimate_leaf_term.md par.3/par.6a): dieselbe
        // OPTIONAL-Begruendung wie bei den beiden Zell-Knoepfen darueber, Wort
        // fuer Wort uebertragbar -- die eingefrorenen Artefakt-Specs
        // (`models/frozen_champions/*/spec.json`,
        // `models/frozen_heuristics/*/spec.json`) und die lebenden
        // `models/*.spec.json` tragen die Felder nicht, und bei
        // `round_est_c == 0` wird der Blatt-Zweig gar nicht betreten: die Spec
        // ohne sie beschreibt bitgenau das Verhalten, das sie schon immer
        // beschrieben hat. Wird der Knopf Rezeptbestandteil, wandert er per
        // `tools/spec_add_field.py` in die lebenden Specs und kann dann auf
        // Pflicht hochgestuft werden.
        let round_est_c = get_optional_non_negative("round_est_c", 0.0)?;
        let round_est_b_profile = match obj.get("round_est_b_profile") {
            None => ROUND_EST_B_PROFILE_DEFAULT,
            Some(v) => {
                let arr = v.as_array().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'round_est_b_profile' ist kein Feld")
                })?;
                if arr.len() != 4 {
                    return Err(format!(
                        "Spec-Datei {path}: 'round_est_b_profile' braucht genau 4 Zahlen \
                         (Runde 1..4), hat {}",
                        arr.len()
                    ));
                }
                let mut out = ROUND_EST_B_PROFILE_DEFAULT;
                for (i, item) in arr.iter().enumerate() {
                    let x = item.as_f64().ok_or_else(|| {
                        format!("Spec-Datei {path}: 'round_est_b_profile'[{i}] ist keine Zahl")
                    })?;
                    // Nenner: dieselbe Bereichspruefung wie bei
                    // `score_utility_b`; `!(x > 0.0)` faengt auch NaN.
                    if !(x > 0.0) {
                        return Err(format!(
                            "Spec-Datei {path}: 'round_est_b_profile'[{i}] muss > 0 sein, ist {x}"
                        ));
                    }
                    out[i] = x;
                }
                out
            }
        };
        // K6 (PREREG_special_tile_yield.md par.13.1): dieselbe
        // OPTIONAL-Begruendung wie bei K4 darueber, Wort fuer Wort
        // uebertragbar -- bei `special_unlock_w == 0` wird der Blatt-Zweig gar
        // nicht betreten, eine Spec ohne die Felder beschreibt also bitgenau
        // das Verhalten, das sie schon immer beschrieben hat. Der Helfer
        // weist negative UND nicht-numerische Werte ab; `beta` faellt ohne
        // Feld auf SPECIAL_UNLOCK_BETA_DEFAULT, `w` auf 0.
        let special_unlock_w = get_optional_non_negative("special_unlock_w", 0.0)?;
        let special_unlock_beta =
            get_optional_non_negative("special_unlock_beta", SPECIAL_UNLOCK_BETA_DEFAULT)?;
        // `PREREG_dome_return_order.md` par.4: dieselbe OPTIONAL-Begruendung
        // wie bei den Feldern darueber. Die eingefrorenen Artefakt-Specs
        // (`models/frozen_champions/*/spec.json`,
        // `models/frozen_heuristics/*/spec.json`) und die lebenden
        // `models/*.spec.json` tragen das Feld nicht, und bei
        // `return_order_mode == 0` ist die Rueckgabe die Ziehreihenfolge --
        // genau das Verhalten, das diese Specs schon immer beschrieben haben
        // (kein zusaetzlicher Netzaufruf, keine zusaetzliche Zufallszahl).
        // Wird der Knopf Rezeptbestandteil, wandert er per
        // `tools/spec_add_field.py` in die lebenden Specs und kann dann auf
        // Pflicht hochgestuft werden.
        let return_order_mode = match obj.get("return_order_mode") {
            None => 0u8,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'return_order_mode' ist keine Zahl")
                })?;
                let max = f64::from(RETURN_ORDER_MODE_MAX);
                if x.fract() != 0.0 || !(0.0..=max).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'return_order_mode' muss eine ganze Zahl 0..{max} sein \
                         (0 Ziehreihenfolge, 1 netzbewertet, 2 Heuristik), ist {x}"
                    ));
                }
                x as u8
            }
        };
        // `PREREG_start_dome_choice.md` par.9c: dieselbe OPTIONAL-Begruendung
        // wie bei `return_order_mode` darueber, Wort fuer Wort uebertragbar.
        // Die eingefrorenen Artefakt-Specs (`models/frozen_champions/*/
        // spec.json`, `models/frozen_heuristics/*/spec.json`) und die lebenden
        // `models/*.spec.json` tragen das Feld nicht, und bei
        // `start_by_search == 0` wird die Startsetzung wie seit jeher von
        // `self_play::choose_start_placement` gelegt -- kein Netzaufruf, keine
        // zusaetzliche Zufallszahl, genau das Verhalten, das diese Specs schon
        // immer beschrieben haben. MUSS deshalb auch nach par.9c weiter laden.
        let start_by_search = match obj.get("start_by_search") {
            None => 0u8,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'start_by_search' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'start_by_search' muss 0 oder 1 sein \
                         (0 Handregel, 1 Suche), ist {x}"
                    ));
                }
                x as u8
            }
        };
        // `PREREG_moon_stack_order.md` par.4: OPTIONAL, aber mit Default 1
        // statt 0 -- anders als bei den Knoepfen darueber ist hier der
        // BESTAND der eingeschaltete Zustand (der Fan-out laeuft seit
        // 2026-07-01 ohne Knopf). Ein fehlendes Feld muss deshalb `1`
        // ergeben, sonst wuerde jede eingefrorene Spec still auf ein anderes
        // Suchverhalten umschalten und jede Elo-Kante gegen ein Artefakt
        // waere tot.
        let moon_order_variants = match obj.get("moon_order_variants") {
            None => MOON_ORDER_VARIANTS_DEFAULT,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'moon_order_variants' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=(MOON_ORDER_VARIANTS_MAX as f64)).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'moon_order_variants' muss 0, 1 oder 2 sein \
                         (0 kanonisch, 1 Fan-out, 2 Nachsuche), ist {x}"
                    ));
                }
                x as u8
            }
        };
        // `PREREG_moon_stack_order.md` par.9: das Budget der Nachsuche JE
        // VARIANTE. OPTIONAL mit Default [`MOON_ORDER_SEARCH_SIMS_DEFAULT`] --
        // eine Spec ohne das Feld beschreibt weiter GENAU dasselbe Verhalten
        // wie vorher, weil der Wert nur bei `moon_order_variants == 2`
        // ueberhaupt gelesen wird und dieser Wert bis heute in keiner Spec
        // steht.
        let moon_order_search_sims = match obj.get("moon_order_search_sims") {
            None => MOON_ORDER_SEARCH_SIMS_DEFAULT,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'moon_order_search_sims' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=100_000.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'moon_order_search_sims' muss eine ganze Zahl \
                         zwischen 0 und 100000 sein (0 = Nachsuche aus), ist {x}"
                    ));
                }
                x as u32
            }
        };
        // par.11 Weg C3: OPTIONAL mit Default 0, damit jede eingefrorene Spec
        // weiter laedt UND weiter dasselbe tut.
        let moon_order_search_scale = match obj.get("moon_order_search_scale") {
            None => MOON_ORDER_SEARCH_SCALE_DEFAULT,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'moon_order_search_scale' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'moon_order_search_scale' muss 0 oder 1 sein, ist {x}"
                    ));
                }
                x as u32
            }
        };
        // par.5e1 (`PREREG_asymmetric_selfplay.md`): OPTIONAL. Fehlt das Feld, gilt
        // der ENV-DEFAULT (`MOSAIC_TAU_TIEBREAK_Q`, Muster `r5_net_solver` unten),
        // nicht eine feste Konstante: die Sonden-Klassen `policy-tb1/-tb2` setzen
        // den Modus ueber den Erzeugungs-Worker, waehrend die Spec der Erzeugung
        // fest bleibt -- eine Konstante liesse ihn dort still verpuffen, und die
        // `engine_config` (Env-Wert) behauptete einen Modus, der nie spielte. Bei
        // ungesetzter Variable ist das der Bestand 0, jede eingefrorene Spec tut
        // also weiter dasselbe. Ein Wert ausser 0/1/2 ist hier ein HARTER Fehler
        // (Spec-Disziplin wie bei `moon_order_search_scale`); die Warnung mit
        // Rueckfall gilt nur fuer die Umgebung (`read_tau_tiebreak_q_env`).
        let tau_tiebreak_q = match obj.get("tau_tiebreak_q") {
            None => read_tau_tiebreak_q_env(),
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'tau_tiebreak_q' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=f64::from(TAU_TIEBREAK_Q_SURVIVORS)).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'tau_tiebreak_q' muss 0, 1 oder 2 sein, ist {x}"
                    ));
                }
                x as u8
            }
        };
        // Variante B (`PREREG_round_transition_search_sampling.md` par.9):
        // OPTIONAL mit Default 0, damit jede eingefrorene Spec weiter laedt UND
        // weiter bitgenau dasselbe beschreibt, was sie schon immer beschrieben
        // hat (gleiche Begruendung wie bei `moon_order_search_scale` darueber).
        let round_transition_leaf = match obj.get("round_transition_leaf") {
            None => ROUND_TRANSITION_LEAF_DEFAULT,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'round_transition_leaf' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'round_transition_leaf' muss 0 oder 1 sein, ist {x}"
                    ));
                }
                x as u32
            }
        };
        // Netz-Stichentscheid im Tiling (par.16.10): OPTIONAL, aber mit dem
        // Default [`crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT`] = 1 --
        // hier ist der BESTAND der eingeschaltete Zustand, eine Spec ohne das
        // Feld beschreibt also weiter bitgenau das, was sie schon immer
        // beschrieben hat (gleiche Begruendung wie bei `moon_order_variants`,
        // dessen Bestand ebenfalls "an" ist).
        let net_tiling_tiebreak = match obj.get("net_tiling_tiebreak") {
            None => crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'net_tiling_tiebreak' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'net_tiling_tiebreak' muss 0 oder 1 sein, ist {x}"
                    ));
                }
                x as u32
            }
        };
        // E1 (`PREREG_evaluator_pretests.md` par.5a) und der Runde-5-Schalter
        // (`PREREG_r5_net_vs_solver.md` par.2): OPTIONAL, 0 oder 1 als ZAHL wie
        // die Nachbarn (`start_by_search`, `net_tiling_tiebreak`). Fehlt das
        // Feld, gilt der ENV-DEFAULT (Muster der Stilmittel unten), nicht eine
        // feste Konstante: der Runde-5-Knopf wirkte bis heute prozessweit auch
        // auf Seiten MIT Spec, und genau das bleibt fuer jede Spec ohne das Feld
        // so -- bitidentisch unter jeder Umgebung. Bei ungesetzter Variable ist
        // der Env-Default der Bestand.
        //
        // Bewusst KEIN JSON-Bool: `spec_env.py` uebersetzt Spec-Felder mit
        // `str(value)` in Env-Text, aus `false` wuerde "False" -- und der
        // Runde-5-Leser behandelt jeden Text ausser "0" als AN.
        let spec_flag = |name: &str, env_default: bool| -> Result<bool, String> {
            match obj.get(name) {
                None => Ok(env_default),
                Some(v) => {
                    let x = v.as_f64().ok_or_else(|| {
                        format!("Spec-Datei {path}: '{name}' ist keine Zahl (0 oder 1)")
                    })?;
                    if x == 0.0 {
                        Ok(false)
                    } else if x == 1.0 {
                        Ok(true)
                    } else {
                        Err(format!("Spec-Datei {path}: '{name}' muss 0 oder 1 sein, ist {x}"))
                    }
                }
            }
        };
        let single_pass_other_val = spec_flag("single_pass_other_val", single_pass_other_val_env())?;
        // par.12b Stufe 2: `two_pass_symmetric` (Arm S) und `two_pass_max_depth` (Arm Z-d).
        // Beide OPTIONAL, ohne Feld Bestand. Sie ordnen den ZWEITEN Pass, den
        // `single_pass_other_val` 1 abschaltet: die Kombination ist sinnlos und
        // ein harter Fehler (auch wenn der Einpass aus der Umgebung kommt).
        let two_pass_symmetric = spec_flag("two_pass_symmetric", false)?;
        let two_pass_max_depth = match obj.get("two_pass_max_depth") {
            None => None,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'two_pass_max_depth' ist keine Zahl (Ganzzahl >= 0)")
                })?;
                if x.fract() != 0.0 || !(0.0..=1000.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'two_pass_max_depth' muss eine Ganzzahl in 0..=1000 sein, ist {x}"
                    ));
                }
                Some(x as u32)
            }
        };
        if single_pass_other_val && (two_pass_symmetric || two_pass_max_depth.is_some()) {
            return Err(format!(
                "Spec-Datei {path}: 'two_pass_symmetric'/'two_pass_max_depth' und 'single_pass_other_val' 1 \
                 schliessen sich aus (es gaebe keinen zweiten Pass zu mitteln oder zu begrenzen)"
            ));
        }
        // Ast W (`PREREG_entity_search_knobs.md` par.4b): `world_check` 0/1/2, die Schwelle ist
        // Pflicht bei 1 (kein Default, Nutzer 2026-12-13), k und der Sims-Bruchteil haben die
        // registrierten Defaults.
        let world_check = match obj.get("world_check") {
            None => WORLD_CHECK_OFF,
            Some(v) => match v.as_f64() {
                Some(x) if x == 0.0 || x == 1.0 || x == 2.0 => x as u8,
                _ => return Err(format!("Spec-Datei {path}: 'world_check' muss 0, 1 oder 2 sein, ist {v}")),
            },
        };
        let world_check_delta_q = match obj.get("world_check_delta_q") {
            None => None,
            Some(v) => match v.as_f64() {
                Some(x) if x.is_finite() && x > 0.0 && x <= 1.0 => Some(x),
                _ => {
                    return Err(format!(
                        "Spec-Datei {path}: 'world_check_delta_q' muss eine Zahl in (0, 1] sein, ist {v}"
                    ))
                }
            },
        };
        if world_check == WORLD_CHECK_ON && world_check_delta_q.is_none() {
            return Err(format!(
                "Spec-Datei {path}: 'world_check' 1 verlangt 'world_check_delta_q' (Pflichtwert ohne Default, \
                 Schwelle aus dem Schattenlauf W0, PREREG_entity_search_knobs.md par.4b)"
            ));
        }
        let world_check_worlds = match obj.get("world_check_worlds") {
            None => WORLD_CHECK_WORLDS_DEFAULT,
            Some(v) => match v.as_f64() {
                Some(x) if x.fract() == 0.0 && (1.0..=16.0).contains(&x) => x as u32,
                _ => return Err(format!("Spec-Datei {path}: 'world_check_worlds' muss eine Ganzzahl in 1..=16 sein, ist {v}")),
            },
        };
        let world_check_sims_frac = match obj.get("world_check_sims_frac") {
            None => WORLD_CHECK_SIMS_FRAC_DEFAULT,
            Some(v) => match v.as_f64() {
                Some(x) if x.is_finite() && x > 0.0 && x <= 4.0 => x,
                _ => return Err(format!("Spec-Datei {path}: 'world_check_sims_frac' muss in (0, 4] liegen, ist {v}")),
            },
        };
        let world_check_node_kinds = match obj.get("world_check_node_kinds") {
            None => None,
            Some(v) => {
                let list = v.as_array().filter(|a| !a.is_empty()).ok_or_else(|| {
                    format!("Spec-Datei {path}: 'world_check_node_kinds' muss eine nichtleere Liste von Knotenarten sein")
                })?;
                let mut on = [false; 5];
                for x in list {
                    let kind = x.as_str().and_then(NodeKind::from_name).ok_or_else(|| {
                        format!("Spec-Datei {path}: 'world_check_node_kinds' kennt {x} nicht (erlaubt: main, rotation, moon_order, stack_sub, slot_only)")
                    })?;
                    on[kind.index()] = true;
                }
                Some(on)
            }
        };
        let r5_net_solver = spec_flag("r5_net_solver", crate::round5::net_solver_enabled())?;
        // Loeser-Bauform und -Budget je Seite (`PREREG_r5_net_vs_solver.md`
        // par.5a): OPTIONAL, fehlt das Feld, gilt der Env-Default -- dieselbe
        // Regel wie bei `r5_net_solver` darueber, eine Spec ohne die Felder
        // beschreibt also weiter bitgenau den Bestand.
        let r5_solver_iterative = spec_flag("r5_solver_iterative", crate::round5::solver_iterative_env())?;
        // PREREG_tree_reuse.md par.2: OPTIONAL, 0 oder 1, fehlt es, gilt der
        // Env-Default (ohne Variable `false` = Bestand). Jede vorhandene Spec
        // ohne das Feld beschreibt damit weiter bitgenau den Bestand.
        let tree_reuse = spec_flag("tree_reuse", read_tree_reuse_env())?;
        // PREREG_tree_reuse.md par.2/par.5.4: OPTIONAL, 0 oder 1, fehlt es, gilt
        // der Env-Default (ohne Variable `true` = Runde 5 mitnehmen). Wirkt nur
        // bei `tree_reuse` an; eine Spec ohne beide Felder bleibt der Bestand.
        let tree_reuse_round5 = spec_flag("tree_reuse_round5", read_tree_reuse_round5_env())?;
        let r5_solver_node_budget = match obj.get("r5_solver_node_budget") {
            None => crate::round5::node_budget(),
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'r5_solver_node_budget' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(1.0..=1_000_000_000.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'r5_solver_node_budget' muss eine ganze Zahl \
                         zwischen 1 und 1000000000 sein, ist {x}"
                    ));
                }
                x as u64
            }
        };
        let envelope_profile = {
            let arr = obj
                .get("envelope_profile")
                .ok_or_else(|| format!("Spec-Datei {path}: Feld 'envelope_profile' fehlt"))?
                .as_array()
                .ok_or_else(|| format!("Spec-Datei {path}: 'envelope_profile' ist kein Feld"))?;
            if arr.len() != 5 {
                return Err(format!(
                    "Spec-Datei {path}: 'envelope_profile' braucht genau 5 Zahlen (Runde 1..5), hat {}",
                    arr.len()
                ));
            }
            let mut out = [0.0f64; 5];
            for (i, v) in arr.iter().enumerate() {
                out[i] = v
                    .as_f64()
                    .ok_or_else(|| format!("Spec-Datei {path}: 'envelope_profile'[{i}] ist keine Zahl"))?;
            }
            out
        };
        // Das Feld ist PFLICHT: die Specs der eingefrorenen Artefakte tragen
        // es, und ein weggelassenes Pflichtfeld waere ein stiller
        // Vertragsbruch.
        //
        // Gueltig sind `hv1` (Elo-Anker) und -- seit dem hv3-Port 2026-09-12
        // -- `hv3`: das hv2-Rezept auf dem HEUTIGEN Motor, samt Phantom-Abzug
        // A2. `hv2` selbst bleibt ABGEWIESEN und wird NICHT still als hv1
        // gefahren: sonst laege genau der Fehler vor, gegen den die Kapselung
        // gebaut ist -- ein Agent, der etwas anderes spielt, als seine Spec
        // sagt. Das hv2-Artefakt bleibt auf seinem MITGELIEFERTEN Wheel
        // lauffaehig und ist damit weiter die einzige hv2-Quelle.
        //
        // UMBENENNUNG 2026-08-28: die Alt-Namen (`v1`, `v2huelle`) sind hier
        // bewusst KEIN Sonderfall -- die Specs der Artefakte tragen den neuen
        // Namen, und wo ein altes Wheel den Alt-Namen braucht, uebersetzt der
        // Treiber an der Prozessgrenze (tools/frozen_name_dialect.py). Eine
        // zweite Akzeptanz hier waere eine zweite Wahrheit.
        let variant_name = obj
            .get("heuristik_variante")
            .ok_or_else(|| format!("Spec-Datei {path}: Feld 'heuristik_variante' fehlt"))?
            .as_str()
            .ok_or_else(|| {
                format!("Spec-Datei {path}: 'heuristik_variante' ist keine Zeichenkette")
            })?;
        let Some(heuristic_variant) = crate::mcts::HeuristicVariant::from_name(variant_name) else {
            let hint = match variant_name {
                "v1" => " Das ist der Name VOR der Umbenennung am 2026-08-28; er heisst \
                         jetzt 'hv1'.",
                "v2huelle" => " Das ist der Name VOR der Umbenennung am 2026-08-28; er \
                               heisst jetzt 'hv2'.",
                "hv2" => " hv2 wurde am 2026-08-26 aus dem Quellstand entfernt \
                          (PREREG_heuristic_v2_long_rows.md par.19). Das Artefakt \
                          models/frozen_heuristics/hv2_generator laeuft weiter auf seinem \
                          mitgelieferten Wheel; auf dem HEUTIGEN Motor heisst dasselbe \
                          Rezept 'hv3' (mit Phantom-Abzug A2, also NICHT zuggleich).",
                _ => "",
            };
            return Err(format!(
                "Spec-Datei {path}: heuristik_variante '{variant_name}' ist in diesem Build \
                 nicht mehr spielbar -- erlaubt: 'hv1', 'hv3'.{hint}"
            ));
        };
        // Stilmittel der Stufen (Schritt 1b). Alle sechs OPTIONAL; fehlt
        // eines, gilt der Wert aus `from_env` -- also das Bestandsverhalten.
        let spec_u32 = |name: &str, lo: f64, hi: f64| -> Result<Option<u32>, String> {
            match obj.get(name) {
                None => Ok(None),
                Some(v) => {
                    let x = v
                        .as_f64()
                        .ok_or_else(|| format!("Spec-Datei {path}: '{name}' ist keine Zahl"))?;
                    if x.fract() != 0.0 || !(lo..=hi).contains(&x) {
                        return Err(format!(
                            "Spec-Datei {path}: '{name}' muss eine ganze Zahl                              zwischen {lo} und {hi} sein, ist {x}"
                        ));
                    }
                    Ok(Some(x as u32))
                }
            }
        };
        let sims = spec_u32("sims", 1.0, 1_000_000.0)?;
        // par.5b: OPTIONAL, fehlt es, bleibt Runde 5 bei den Sims der Partie
        // (`None`, Bestand). Gleiche Grenzen wie `sims`.
        let r5_net_sims = spec_u32("r5_net_sims", 1.0, 1_000_000.0)?;
        // par.4d (Ast R): OPTIONAL, fehlt es, laufen Runde 1-4 mit den Basis-Sims
        // (`None`, Bestand). Genau vier ganze Zahlen, je mit den Grenzen von `sims`.
        let round_net_sims: Option<[u32; 4]> = match obj.get("round_net_sims") {
            None => None,
            Some(v) => {
                let arr = v.as_array().filter(|a| a.len() == 4).ok_or_else(|| {
                    format!(
                        "Spec-Datei {path}: 'round_net_sims' muss eine Liste mit genau vier \
                         ganzen Zahlen sein (Runde 1-4), ist {v}"
                    )
                })?;
                let mut out = [0u32; 4];
                for (slot, x) in out.iter_mut().zip(arr) {
                    let f = x.as_f64().filter(|f| f.fract() == 0.0 && (1.0..=1_000_000.0).contains(f));
                    *slot = f.ok_or_else(|| {
                        format!(
                            "Spec-Datei {path}: 'round_net_sims' braucht ganze Zahlen zwischen 1 \
                             und 1000000, Eintrag {x}"
                        )
                    })? as u32;
                }
                Some(out)
            }
        };
        // par.4d Arm R2: OPTIONAL, fehlt es, `None` (Bestand). Objekt mit genau
        // den fuenf Knotenarten, je ganze Zahl mit den Grenzen von `sims`.
        let node_kind_net_sims: Option<NodeKindSims> = match obj.get("node_kind_net_sims") {
            None => None,
            Some(v) => {
                let map = v.as_object().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'node_kind_net_sims' muss ein Objekt sein, ist {v}")
                })?;
                if let Some(unknown) = map.keys().find(|k| NodeKind::from_name(k).is_none()) {
                    return Err(format!(
                        "Spec-Datei {path}: 'node_kind_net_sims' kennt den Schluessel '{unknown}' nicht \
                         (erlaubt: main, rotation, moon_order, stack_sub, slot_only)"
                    ));
                }
                let mut out = NodeKindSims { main: 0, rotation: 0, moon_order: 0, stack_sub: 0, slot_only: 0 };
                for kind in NodeKind::ALL {
                    let x = map.get(kind.name()).ok_or_else(|| {
                        format!("Spec-Datei {path}: 'node_kind_net_sims' fehlt der Schluessel '{}'", kind.name())
                    })?;
                    let f = x.as_f64().filter(|f| f.fract() == 0.0 && (1.0..=1_000_000.0).contains(f));
                    *out.slot_mut(kind) = f.ok_or_else(|| {
                        format!(
                            "Spec-Datei {path}: 'node_kind_net_sims' braucht ganze Zahlen zwischen 1 \
                             und 1000000, '{}' ist {x}",
                            kind.name()
                        )
                    })? as u32;
                }
                Some(out)
            }
        };
        if node_kind_net_sims.is_some() && round_net_sims.is_some() {
            return Err(format!(
                "Spec-Datei {path}: 'node_kind_net_sims' und 'round_net_sims' schliessen sich aus \
                 (beide ersetzen die Basis-Sims in Runde 1-4)"
            ));
        }
        // par.6b Nachtrag: OPTIONAL, 0 oder 1 als ZAHL (kein JSON-Bool, wie
        // `tiling_value_select`); fehlt es, Bestand (`false`).
        let pcr_cheap_node_kinds = match obj.get("pcr_cheap_node_kinds") {
            None => false,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'pcr_cheap_node_kinds' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'pcr_cheap_node_kinds' muss 0 oder 1 sein, ist {x}"
                    ));
                }
                x == 1.0
            }
        };
        // par.4i S0: OPTIONAL, 0 oder 1 als ZAHL (kein JSON-Bool, Begruendung
        // bei `spec_flag` oben); fehlt es, Bestand (`false`).
        let tiling_value_select = match obj.get("tiling_value_select") {
            None => false,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'tiling_value_select' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'tiling_value_select' muss 0 oder 1 sein, ist {x}"
                    ));
                }
                x == 1.0
            }
        };
        // par.4i-b S1: OPTIONAL, 0 oder 1 als ZAHL wie `tiling_value_select`;
        // fehlt es, Bestand (`false`).
        let tiling_policy = match obj.get("tiling_policy") {
            None => false,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'tiling_policy' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'tiling_policy' muss 0 oder 1 sein, ist {x}"
                    ));
                }
                x == 1.0
            }
        };
        // par.4i-h-7 S3: OPTIONAL, 0 oder 1 als ZAHL wie `tiling_policy`; fehlt es, Bestand.
        let chip_policy_prior = match obj.get("chip_policy_prior") {
            None => false,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'chip_policy_prior' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'chip_policy_prior' muss 0 oder 1 sein, ist {x}"
                    ));
                }
                x == 1.0
            }
        };
        // par.4i S2: OPTIONAL, ganze Zahl 0..=MAX als ZAHL; fehlt es, Bestand (0).
        let tiling_search_sims = match obj.get("tiling_search_sims") {
            None => 0,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'tiling_search_sims' ist keine Zahl")
                })?;
                let max = crate::tiling_search::TILING_SEARCH_MAX_SIMS as f64;
                if x.fract() != 0.0 || !(0.0..=max).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'tiling_search_sims' muss eine ganze Zahl 0..={max} sein, ist {x}"
                    ));
                }
                x as u32
            }
        };
        // par.4i-c SR5: OPTIONAL, 0 oder 1 als ZAHL wie `tiling_value_select`;
        // fehlt es, Bestand (`false`).
        let round5_tiling_enumeration = match obj.get("round5_tiling_enumeration") {
            None => false,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'round5_tiling_enumeration' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'round5_tiling_enumeration' muss 0 oder 1 sein, ist {x}"
                    ));
                }
                x == 1.0
            }
        };
        // par.4i-d ST: OPTIONAL, 0 oder 1 als ZAHL wie `tiling_value_select`;
        // fehlt es, Bestand (`false`).
        let tiling_leaf_enumeration = match obj.get("tiling_leaf_enumeration") {
            None => false,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'tiling_leaf_enumeration' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'tiling_leaf_enumeration' muss 0 oder 1 sein, ist {x}"
                    ));
                }
                x == 1.0
            }
        };
        // par.4i-h-5 H2: OPTIONAL, 0 oder 1 als ZAHL; 1 nur zusammen mit ST.
        let tiling_leaf_round5 = match obj.get("tiling_leaf_round5") {
            None => false,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'tiling_leaf_round5' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'tiling_leaf_round5' muss 0 oder 1 sein, ist {x}"
                    ));
                }
                if x == 1.0 && !tiling_leaf_enumeration {
                    return Err(format!(
                        "Spec-Datei {path}: 'tiling_leaf_round5' 1 braucht 'tiling_leaf_enumeration' 1"
                    ));
                }
                x == 1.0
            }
        };
        // par.4f Arm H2: OPTIONAL, endliche Zahl >= 0; fehlt es, der Env-Wert
        // (`floor_shaping_weight`, bitgleich zum frueheren direkten Lesen).
        let floor_shaping_w = match obj.get("floor_shaping_w") {
            None => floor_shaping_weight(),
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'floor_shaping_w' ist keine Zahl")
                })?;
                if !x.is_finite() || x < 0.0 {
                    return Err(format!(
                        "Spec-Datei {path}: 'floor_shaping_w' muss eine endliche Zahl >= 0 sein, ist {x}"
                    ));
                }
                x
            }
        };
        // par.4 K6b: OPTIONAL, 0 oder 1 als ZAHL; fehlt es, Bestand (`false`).
        let stack_chance = match obj.get("stack_chance") {
            None => false,
            Some(v) => {
                let x = v
                    .as_f64()
                    .ok_or_else(|| format!("Spec-Datei {path}: 'stack_chance' ist keine Zahl"))?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!("Spec-Datei {path}: 'stack_chance' muss 0 oder 1 sein, ist {x}"));
                }
                x == 1.0
            }
        };
        // par.7c (Kalibrierungs-Arena): OPTIONAL; fehlt es oder sind alle fuenf
        // Faktoren genau 1,0, Bestand (`None`, frueher Ausstieg im Blattpfad).
        let leaf_value_round_scale = parse_leaf_value_round_scale(path, obj.get("leaf_value_round_scale"))?;
        if leaf_value_round_scale.is_some() && round_transition_leaf == ROUND_TRANSITION_LEAF_ON {
            return Err(format!(
                "Spec-Datei {path}: 'leaf_value_round_scale' und 'round_transition_leaf' 1 schliessen sich aus \
                 (das Rundenuebergangs-Blatt ist nicht skaliert)"
            ));
        }
        if (two_pass_symmetric || two_pass_max_depth.is_some()) && round_transition_leaf == ROUND_TRANSITION_LEAF_ON {
            return Err(format!(
                "Spec-Datei {path}: 'two_pass_symmetric'/'two_pass_max_depth' und 'round_transition_leaf' 1 \
                 schliessen sich aus (das Rundenuebergangs-Blatt ruft den Netzwert ueber `net_leaf_eval_with` \
                 ohne Mittelung und ohne Tiefe)"
            ));
        }
        let root_noise = match obj.get("root_noise") {
            None => None,
            Some(v) => Some(
                v.as_bool()
                    .ok_or_else(|| format!("Spec-Datei {path}: 'root_noise' ist kein Bool"))?,
            ),
        };
        // Das Feld ist u8, der Helfer liefert u32 -- der Cast steht hier und
        // nicht im Helfer, damit der Helfer fuer alle Zahlenfelder gilt.
        let action_temp = spec_u32("action_temp", 0.0, 2.0)?
            .map(|v| v as u8)
            .unwrap_or_else(action_temp_mode);
        let tau_argmax_from_move = spec_u32("tau_argmax_from_move", 0.0, 1_000_000.0)?
            .unwrap_or_else(|| tau_argmax_from_move().unwrap_or(0) as u32);
        let deviate_prob = match obj.get("deviate_prob") {
            None => crate::self_play::deviate_prob(),
            Some(v) => {
                let x = v
                    .as_f64()
                    .ok_or_else(|| format!("Spec-Datei {path}: 'deviate_prob' ist keine Zahl"))?;
                if !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'deviate_prob' muss in [0, 1] liegen, ist {x}"
                    ));
                }
                x
            }
        };
        // Untergrenze 2 wie `self_play::sanitize_deviate_candidates`: unter zwei
        // Kandidaten gibt es nichts zu filtern, das waere keine Abweichungsregel.
        let deviate_candidates = spec_u32("deviate_candidates", 2.0, 1_000_000.0)?
            .unwrap_or_else(|| crate::self_play::deviate_candidates() as u32);
        // Code-Review 2026-10-02 Befund 22a: `r5_net_sims` wirkt nur, wenn die
        // NETZSUCHE Runde 5 spielt (`r5_adjusted_base_sims`); bei
        // `r5_net_solver` an uebernimmt der Loeser, und das Feld war bis dahin
        // STILL wirkungslos. Warnung statt Ablehnung, weil `r5_net_solver` auch
        // aus der Umgebung kommen kann (`MOSAIC_R5_NET_SOLVER`, Env-Default des
        // Felds): dieselbe Spec ist unter der einen Kette wirksam und unter der
        // anderen nicht, und ein Werkzeug, das die Spec nur liest, soll daran
        // nicht scheitern. Einmal je Pfad und Prozess.
        if let Some(msg) = r5_net_sims_ineffective_warning(path, r5_net_sims, r5_net_solver) {
            static WARNED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
            let mut warned = WARNED.lock().unwrap_or_else(|e| e.into_inner());
            if !warned.iter().any(|p| p == path) {
                warned.push(path.to_string());
                eprintln!("{msg}");
            }
        }

        Ok(Self {
            implicit_minimax_alpha,
            long_row_init_shaping_w,
            score_utility_c,
            score_utility_b,
            score_utility_root_margin: None,
            envelope_search_c,
            envelope_tiling_w,
            envelope_profile,
            envelope_tiling_value_w,
            envelope_projection_mode,
            envelope_flush_w,
            envelope_hull_form,
            special_row6_w,
            dead_cell_w,
            out_wild_w,
            round_est_c,
            round_est_b_profile,
            special_unlock_w,
            special_unlock_beta,
            return_order_mode,
            start_by_search,
            moon_order_variants,
            moon_order_search_sims,
            moon_order_search_scale,
            tau_tiebreak_q,
            round_transition_leaf,
            round_transition_leaf_ctx: None,
            net_tiling_tiebreak,
            single_pass_other_val,
            two_pass_symmetric,
            two_pass_max_depth,
            world_check,
            world_check_delta_q,
            world_check_worlds,
            world_check_sims_frac,
            world_check_node_kinds,
            r5_net_solver,
            r5_solver_iterative,
            r5_solver_node_budget,
            r5_net_sims,
            round_net_sims,
            node_kind_net_sims,
            pcr_cheap_node_kinds,
            tiling_value_select,
            tiling_policy,
            chip_policy_prior,
            tiling_search_sims,
            round5_tiling_enumeration,
            tiling_leaf_enumeration,
            tiling_leaf_round5,
            tiling_leaf_ctx: None,
            floor_shaping_w,
            stack_chance,
            leaf_value_round_scale,
            tree_reuse,
            tree_reuse_round5,
            heuristic_variant,
            sims,
            root_noise,
            action_temp,
            tau_argmax_from_move,
            deviate_prob,
            deviate_candidates,
            // Klasse W (par.3b, par.5d): kein Spec-Feld (Env-Knoepfe der
            // Erzeugung, damit der Rezept-Waechter aussagekraeftig bleibt).
            dome_dice_side: None,
            dome_dice_last_round: None,
        })
    }
}
