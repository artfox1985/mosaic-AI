//! Drafting-Policy des Netz-Self-Plays mit Statistik (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Drafting-Policy aus der Netz-Suche: Trainingsziel = Gumbels completed-Q-
/// Softmax `π'(a) = softmax(ln(prior(a)) + σ(completedQ(a)))` über ALLE
/// Wurzelkandidaten (`net_mcts::net_root_child_stats_and_policy`, ersetzt
/// die vorherige rohe Visit-Verteilung N/ΣN, siehe STATUS.md "Gumbel
/// AlphaZero", Punkt 4 -- unbesuchte Kandidaten tragen jetzt via `v_mix`
/// echte Wahrscheinlichkeitsmasse statt Null). Die tatsächlich GESPIELTE
/// Aktion bleibt bewusst UNVERÄNDERT besuchsbasiert (τ=1, Sampling; plus
/// Dirichlet-Wurzel-Noise im PUCT-Legacy-Pfad) -- AUSSER
/// `deterministic=true`: dann wird wie in der Arena immer der meistbesuchte
/// Zug gespielt. Nur das aufgezeichnete Policy-Ziel ändert sich, nicht die
/// Selbstspiel-Trajektorie/Explorationsvielfalt.
/// Zwei Knoepfe koennen die ZUGWAHL (und nur sie) davon abbringen, beide
/// Default AUS: `MOSAIC_TAU_ARGMAX_FROM_MOVE` (argmax ab Halbzug N) und
/// `MOSAIC_ACTION_TEMP` (aktionsabhaengige Temperatur `visits^(1/T(n))`,
/// PREREG_v25_window.md par.14) -- Reihenfolge und Begruendung an der
/// `idx`-Berechnung unten.
/// Rückgabe seit dem Root-Q-Logging (v19-Vorbereitung, siehe
/// `net_mcts::net_root_child_stats_and_policy`-Doku): drittes Element ist
/// der Wurzel-Q-Wert der Suche (`Some`, außer bei leerer/fehlgeschlagener
/// Suche) -- additiv, ändert weder die gewählte Aktion noch das Policy-Ziel.
/// VIERTES Element (Task #35, Ranking-Loss-Vorlauf): completed-Q je
/// Wurzelkandidat, EXAKT dieselbe Reihenfolge/Länge wie das zweite
/// Rückgabeelement (`policy`) -- siehe
/// `net_mcts::net_root_child_stats_and_policy`-Doku für Perspektive/Skala.
/// Leerer Vektor im Fallback-Zweig unten (kein Kandidatensatz).
/// `move_number`: fortlaufender 1-basierter Halbzug-Zaehler DIESER Partie
/// (beide Spieler zusammen gezaehlt, siehe `play_net_self_play_game`s
/// `move_number`-Deklaration) -- einziger Zweck ist die τ-Annealing-
/// Schwellenpruefung (`net_mcts::tau_argmax_from_move`) unten. Beim ZWEITEN
/// Aufrufer (`mean_rollout_diff`, `deterministic=true`) wird `0` als
/// bedeutungsloser Platzhalter uebergeben -- der `deterministic`-Zweig hat
/// dort ohnehin Vorrang, der τ-Zweig ist unerreichbar.
///
/// Duenner Wrapper um [`net_drafting_policy_with_fallback_flag`] (#16), der
/// die Rueckfall-Meldung verwirft -- fuer die Aufrufer, die kein Record
/// schreiben (`lib.rs::net_drafting_policy_states_json_batch`, die
/// Stufe-1-Fortsetzung). Gleiche Aufrufe, gleicher RNG-Verbrauch.
#[allow(clippy::too_many_arguments)]
pub(crate) fn net_drafting_policy<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    actions: &[Action],
    base_sims: u32,
    c_puct: f64,
    rng: &mut R,
    add_root_noise: bool,
    deterministic: bool,
    move_number: u64,
    tau_argmax_override: Option<usize>,
    search_config: &crate::net_mcts::SearchConfig,
) -> (Action, Vec<Value>, Option<f64>, Vec<f64>) {
    let (chosen, policy, root_q, child_q, _fallback, _policy_kl) = net_drafting_policy_with_fallback_flag(
        net, state, actions, base_sims, c_puct, rng, add_root_noise, deterministic, move_number,
        tau_argmax_override, search_config,
    );
    (chosen, policy, root_q, child_q)
}

/// Rumpf von [`net_drafting_policy`] mit FUENFTEM Rueckgabewert (#16): `true`
/// genau dann, wenn der Zufalls-Rueckfall gegriffen hat (leere/nutzlose
/// Suchstatistik, Zug = zufaellige legale Aktion, Policy-Ziel = Eins darauf).
/// Einziger Aufrufer mit Record ist `NetSelfPlayAgent::decide`.
///
/// SECHSTER Rueckgabewert (PREREG_targeted_branching.md par.7): die
/// Policy-Diskrepanz `KL(completed-Q-Ziel || Prior)` an der Wurzel dieser
/// Suche ([`policy_kl_by_id`]). NUR berechnet, wenn
/// `MOSAIC_EXCURSION_KL_WEIGHT=1` ([`excursion_kl_weight_enabled`]), sonst
/// `None` -- reine Arithmetik auf Werten, die die Suche ohnehin liefert (kein
/// Netzaufruf, kein RNG-Zug), Zugwahl und Policy-Ziel bleiben unberuehrt.
/// `None` auch im Rueckfall-Zweig (keine brauchbare Suche).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn net_drafting_policy_with_fallback_flag<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    actions: &[Action],
    base_sims: u32,
    c_puct: f64,
    rng: &mut R,
    add_root_noise: bool,
    deterministic: bool,
    move_number: u64,
    tau_argmax_override: Option<usize>,
    search_config: &crate::net_mcts::SearchConfig,
) -> (Action, Vec<Value>, Option<f64>, Vec<f64>, bool, Option<f64>) {
    // Duenner Wrapper: derselbe Rumpf, derselbe RNG-Verbrauch, die
    // Wurzelstatistik (siebter Wert) wird verworfen.
    let (chosen, policy, root_q, child_q, fallback, policy_kl, _stats) = net_drafting_policy_with_stats(
        net, state, actions, base_sims, c_puct, rng, add_root_noise, deterministic, move_number,
        tau_argmax_override, search_config,
    );
    (chosen, policy, root_q, child_q, fallback, policy_kl)
}

/// Rumpf von [`net_drafting_policy_with_fallback_flag`] mit SIEBTEM Rueckgabewert
/// (`PREREG_asymmetric_selfplay.md` par.5d3 Punkt 1): die Wurzelstatistik der
/// Suche `(Aktion, Besuche, Q)` in Kinderreihenfolge (im Rueckfall-Zweig die
/// unbrauchbare Statistik, wie sie kam). Reines Durchreichen, Zugwahl, Ziele
/// und RNG-Verbrauch unveraendert. Einziger Verbraucher mit Statistik:
/// `dice_search_choice` (eps-Fenster der Platzwahl der Wuerfel-Seite).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn net_drafting_policy_with_stats<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    actions: &[Action],
    base_sims: u32,
    c_puct: f64,
    rng: &mut R,
    add_root_noise: bool,
    deterministic: bool,
    move_number: u64,
    // Weg B (`PREREG_start_position_seeding.md` par.9f): `Some(k)` ersetzt
    // das GLOBALE `net_mcts::tau_argmax_from_move()` fuer DIESEN Aufruf --
    // der Ausflug braucht einen vom Hauptpartie-Umschaltpunkt (Weg A)
    // UNABHAENGIGEN, relativ zu seinem eigenen `move_number` gezaehlten
    // Schwellenwert. `None` (alle Bestandsaufrufer) = byte-identisch: exakt
    // dieselbe globale Env-Var-Abfrage wie vor diesem Parameter.
    tau_argmax_override: Option<usize>,
    search_config: &crate::net_mcts::SearchConfig,
) -> (
    Action,
    Vec<Value>,
    Option<f64>,
    Vec<f64>,
    bool,
    Option<f64>,
    Vec<(Action, u32, f64)>,
) {
    let sims = net_effective_sims(base_sims, actions.len());
    // PREREG_targeted_branching.md par.7: dieselbe Suche wie ueber
    // `net_root_child_stats_and_policy` (dessen Rumpf das IST), zusaetzlich die
    // Wurzel-Priors als fuenfter Wert -- reines Auslesen, kein RNG-Zug.
    let (stats, completed_q_policy, root_q, root_child_q, root_prior, root_own) =
        crate::net_mcts::net_root_child_stats_policy_prior_and_own(
            net, state, sims, c_puct, add_root_noise, rng, search_config,
        );
    let total: f64 = stats.iter().map(|(_, v, _)| *v as f64).sum();
    if stats.is_empty() || !(total > 0.0) {
        // BUGFIX (2026-08-02): dieser Fallback (leere/nutzlose `stats` -- der
        // Baum konnte keine brauchbare Besuchsverteilung liefern, Zugwahl
        // faellt auf eine rein zufaellige legale Aktion zurueck) warf bisher
        // ein eventuell bereits von `net_root_child_stats_and_policy`
        // erfolgreich berechnetes `Some(root_q)` weg und gab hartkodiert
        // `None` zurueck. `root_q` (Wurzel-Gewinnwahrscheinlichkeit) ist von
        // der Policy-/Zugwahl-Frage UNABHAENGIG: `nodes[0].value/visits`
        // (bzw. Runde-5-`mcts_q`) ist unabhaengig davon gueltig, ob die
        // KIND-Statistiken fuer eine sinnvolle Zugauswahl ausreichen --
        // daher jetzt durchgereicht statt verworfen. `stats`/`total`/die
        // Zugwahl selbst bleiben unveraendert (Sicherheitsregel: KEINE
        // Aenderung an der tatsaechlich gespielten Aktion).
        //
        // Einordnung (2026-08-02, nach diesem Fix erneut gemessen): ein
        // frueherer Rauchtest waehrend Task #14 hatte faelschlich eine
        // "~20%-Root-Q-Luecke" gemeldet -- das Diagnose-Skript zaehlte
        // `tiling_step`-Records (haben ebenfalls "policy"/"valid_actions",
        // durchlaufen aber NIE `net_drafting_policy`, `root_q` fehlt dort BY
        // DESIGN) faelschlich als "Mehr-Aktionen-Drafting-Entscheide" mit.
        // Nach Korrektur der Messung (Tiling-/StartPlacement-Records korrekt
        // ausgeschlossen) lag die Root-Q-Abdeckung fuer ECHTE Mehr-Aktionen-
        // Drafting-Entscheide SCHON VOR diesem Fix bei 100% (863/863 direkt
        // instrumentierte `net_drafting_policy`-Aufrufe, `v19_2d_best`) --
        // dieser Fallback-Zweig wurde in der Praxis nie beobachtet
        // (`stats.is_empty()||!(total>0.0)` scheint bei laufender Suche
        // faktisch nie einzutreten). Der Fix bleibt trotzdem drin (echte,
        // harmlose Korrektheits-Verbesserung fuer den theoretischen Fall,
        // Praezedenzfall Memory `feedback_correctness_over_measured_benefit`
        // -- Korrektheits-Fixes bleiben auch bei flachem/keinem gemessenen
        // Effekt), aber die urspruenglich gemeldete ~20%-Zahl war ein
        // Messfehler in der eigenen Diagnose, kein reales Engine-Verhalten.
        //
        // #16 (Code-Review 2026-09-26): das Policy-Ziel hier ist eine Eins auf
        // einem ZUFALLSZUG. Gemeldet ueber den fuenften Wert; der Aufrufer
        // schreibt daraus die Record-Flagge `fallback_random_action`.
        let a = actions.choose(rng).cloned().unwrap_or(Action::Pass);
        return (
            a.clone(),
            vec![json!({ "action": action_to_env_dict(state, &a), "prob": 1.0 })],
            root_q,
            Vec::new(),
            true,
            // par.7: keine brauchbare Suche -> keine Diskrepanz (Gewicht 0).
            None,
            // par.5d3: die (unbrauchbare) Statistik, wie sie kam.
            stats,
        );
    }
    // Task #35: `root_child_q` MUSS exakt dieselbe Reihenfolge/Länge wie
    // `completed_q_policy` haben (beide kommen aus derselben Baum-/Wald-
    // Traversierung, siehe `net_mcts::root_completed_q_raw`/-`policy`-Doku)
    // -- debug_assert statt stillem Vertrauen, damit ein künftiger
    // Refactor-Bug sofort in Tests auffällt statt als stille
    // Trainingsdaten-Korruption (falsch gepaarte Geschwister-Q-Werte).
    debug_assert_eq!(
        completed_q_policy.len(),
        root_child_q.len(),
        "root_child_q muss dieselbe Laenge wie completed_q_policy haben"
    );
    debug_assert!(
        completed_q_policy.iter().zip(root_child_q.iter()).all(|((a1, _), (a2, _))| a1 == a2),
        "root_child_q muss aktionsweise exakt zu completed_q_policy passen (gleiche Reihenfolge)"
    );
    let policy: Vec<Value> = completed_q_policy
        .iter()
        .map(|(a, p)| json!({ "action": action_to_env_dict(state, a), "prob": p }))
        .collect();
    let child_q: Vec<f64> = root_child_q.iter().map(|(_, q)| *q).collect();
    let weights: Vec<f64> = stats.iter().map(|(_, v, _)| *v as f64).collect();
    let idx = if deterministic {
        // Fund 2 (B2, Vollaudit 2026-07-21): Tie-Break visits, dann Q --
        // gleiches Muster wie net_mcts::best_root_child. Nacktes
        // max_by(visits) ließe bei Gleichstand den LETZTEN Eintrag
        // (= niedrigster Prior) gewinnen. Seit par.5e1 als
        // `visits_then_q_index` ausgelagert (wortgleicher Rumpf), weil Modus 1
        // des tau-Stichentscheids dieselbe Ordnung braucht.
        visits_then_q_index(&stats)
    } else if tau_argmax_override
        .or_else(crate::net_mcts::tau_argmax_from_move)
        .is_some_and(|n| move_number as usize >= n)
    {
        // τ-Annealing (PREREG_search_path_remeasurements.md, Messung 3):
        // `MOSAIC_TAU_ARGMAX_FROM_MOVE=N` gesetzt UND dieser Halbzug (>=N) --
        // ab hier wird der argmax der Besuchsverteilung gespielt statt
        // gesampelt. NUR die Zugwahl aendert sich: `policy`/`root_q`/
        // `child_q` oben sind bereits fertig berechnet (completed-Q-Softmax-
        // Zielverteilung fuer das Training) und bleiben UNVERAENDERT -- exakt
        // wie im `deterministic`-Zweig oben, der dieselben Werte unangetastet
        // laesst. RNG-Verbrauch: der `weighted_index`-Zug (ein
        // `rng.random_range`-Aufruf) entfaellt in diesem Zweig -- das
        // verschiebt den RNG-Strom nachfolgender Ziehungen (z.B.
        // `moon_order_target`) gegenueber dem Default-Lauf, ist aber
        // unschaedlich: dieser Zweig ist nur erreichbar, wenn die Env-Var
        // explizit gesetzt ist (Nicht-Default). Bei AUS (Default, `None`)
        // bleibt dieser `else if` immer falsch -- Parität gilt nur fuer
        // Default AUS, siehe `net_mcts::tau_argmax_from_move`-Doku.
        //
        // Stichentscheid (`PREREG_asymmetric_selfplay.md` par.5e/par.5e1,
        // `search_config.tau_tiebreak_q`): 0 = Bestand, `argmax_index` der
        // Besuche (Gleichstand = ERSTER Eintrag in Kinderreihenfolge, ohne Q),
        // der neue Zweig wird nicht betreten. 1 = Besuche, dann Q (Ordnung des
        // `deterministic`-Zweigs); 2 = hoechstes Q unter den Halving-
        // Ueberlebenden, ohne Ueberlebende wie 1. Wie bei der Temperatur unten
        // aendert das NUR die gespielte Aktion: `policy`, `root_q`, `child_q`
        // sind oben fertig, kein RNG-Zug in keinem Modus.
        match search_config.tau_tiebreak_q {
            crate::net_mcts::TAU_TIEBREAK_Q_DEFAULT => argmax_index(&weights),
            mode => tau_tiebreak_index(&stats, root_own.as_ref(), mode),
        }
    } else if let Some((tempered, tempered_total)) =
        action_temp_weights(&weights, actions.len(), crate::net_mcts::action_temp_mode())
    {
        // Aktionsabhaengige Temperatur (PREREG_v25_window.md par.14, Arme
        // S2/S5, Knopf `MOSAIC_ACTION_TEMP`): gesampelt wird aus
        // `visits^(1/T(n))` statt aus den rohen Besuchen, mit der Staffel des
        // Heuristik-Pfads (`action_temp_for`, n = `actions.len()`).
        //
        // REIHENFOLGE (bewusst NICHT geaendert): `deterministic` und der
        // τ-Zweig oben haben Vorrang. Ist der Umschaltpunkt erreicht, wird
        // argmax gespielt -- und dort ist die Temperatur ohnehin wirkungslos,
        // weil `x^(1/T)` fuer `x >= 0` und `T > 0` streng monoton steigt: die
        // Rangfolge der Gewichte und damit `argmax_index` (Gleichstand: erster
        // Eintrag) bleiben gleich. Deshalb wird sie dort gar nicht erst
        // berechnet.
        //
        // TRAININGSZIEL UNBERUEHRT: `policy` stammt oben aus
        // `completed_q_policy` (Gumbels completed-Q-Softmax aus
        // `net_root_child_stats_and_policy`) und wird aus `weights` NICHT
        // gespeist; `root_q`/`child_q` ebenso wenig. Die Temperatur veraendert
        // ausschliesslich die GESPIELTE Aktion -- exakt wie der
        // `deterministic`- und der τ-Zweig.
        //
        // RNG: es bleibt bei GENAU EINEM `weighted_index`-Zug wie im
        // Bestandszweig darunter, der Zufallsstrom verschiebt sich also nicht
        // (anders als im τ-Zweig, der den Zug ganz entfallen laesst).
        weighted_index(&tempered, tempered_total, rng)
    } else {
        weighted_index(&weights, total, rng)
    };
    // `PREREG_moon_stack_order.md` par.9 (Stufe 3): die Mondstapel-Reihenfolge
    // ist bei `moon_order_variants == 2` kein Alternativzug mehr, sondern ein
    // FOLGESCHRITT der Zugwahl -- sie wird hier, nach dem Sampling,
    // nachgesucht. Bei 0 und 1 ist der Aufruf ein Early-Out (kein Netzaufruf,
    // keine Zufallszahl, `rng` unberuehrt), der Zufallsstrom dieser Schleife
    // verschiebt sich also nicht. Das TRAININGSZIEL bleibt unberuehrt:
    // `policy` kommt aus `completed_q_policy`, und die Aktions-ID kodiert die
    // Reihenfolge ohnehin nicht (par.6; der Aktionsraum blieb damals 406 -- seit Weg A,
    // par.12.6, hat die Reihenfolge eigene IDs, dann laeuft dieser Zweig aber gar nicht).
    let chosen = crate::net_mcts::moon_order_post_search(
        net,
        None,
        state,
        Some(stats[idx].0.clone()),
        c_puct,
        rng,
        search_config,
    )
    .unwrap_or_else(|| stats[idx].0.clone());
    // PREREG_targeted_branching.md par.7: Policy-Diskrepanz nur bei aktivem
    // Knopf. Bei Knopf 0 wird nichts berechnet (der Getter ist ein
    // OnceLock-Lesezugriff) -- byte-identischer Bestand.
    let policy_kl = if excursion_kl_weight_enabled() {
        policy_kl_by_id(state, &completed_q_policy, &root_prior)
    } else {
        None
    };
    (chosen, policy, root_q, child_q, false, policy_kl, stats)
}

/// Task #35 (Ranking-Loss-Vorlauf): entscheidet, ob das additive
/// `root_child_q`-JSON-Feld fuer einen Drafting-Record geschrieben werden
/// soll, und baut bei "ja" den `Value`. `None` (Feld fehlt komplett) wenn
/// entweder (a) kein echter Kandidatensatz vorliegt (`root_child_q.is_empty()`
/// -- Ein-Aktion-Kurzschluss, Tiling-Schritt, oder der seltene leere-Stats-
/// Fallback in `net_drafting_policy`) oder (b) das Logging per Env-Var/Test-
/// Override abgeschaltet ist (`net_mcts::root_child_q_logging_enabled`,
/// Default AN, `MOSAIC_ROOT_CHILD_Q=0` schaltet ab). Eigene, kleine, reine
/// Funktion statt Inline-Code im Spielloop -- damit sich das Gating isoliert
/// unit-testen laesst, OHNE ein komplettes Self-Play-Spiel zu durchlaufen
/// (volle Spiele sind wegen `round_transition_deep`s wall-clock-Deadlines
/// grundsaetzlich nicht lauflaengendeterministisch, siehe
/// `net_drafting_policy`-Kommentare weiter oben).
pub(super) fn root_child_q_field(root_child_q: &[f64]) -> Option<Value> {
    if root_child_q.is_empty() || !crate::net_mcts::root_child_q_logging_enabled() {
        return None;
    }
    Some(json!(root_child_q))
}
