//! Suchknoten, Aktionslisten und Knotenbau (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

pub(super) struct Node {
    pub(super) parent: Option<usize>,
    pub(super) children: Vec<usize>,
    /// Noch nicht expandierte (Aktion, Prior), absteigend nach Prior sortiert.
    pub(super) untried: Vec<(Action, f32)>,
    pub(super) action: Option<Action>,
    pub(super) player_who_acted: usize,
    pub(super) visits: u32,
    pub(super) value: f64,
    /// Prior, den der Elternknoten dieser Aktion zugewiesen hat (für PUCT).
    pub(super) prior: f32,
    pub(super) state: GameState,
    pub(super) terminal: bool,
    /// DFS-Solver-Blattwert am Knotenzustand (je Spieler) – Backprop-Blattwert.
    pub(super) leaf_value: [f64; 2],
    /// Gesamtzahl legaler Züge VOR Moon-Order-Expansion (= Basis-Aktionen) –
    /// für die "Gültige Aktionen"-Anzeige (Server-Debug-UI), unabhängig davon,
    /// wie viele davon durchs Widening tatsächlich zu Kindern wurden.
    pub(super) n_actions: usize,
    /// PREREG_denial_tiebreak.md (Task E3): roher `points_head`-Output dieses
    /// Knotens (ego-perspektivisch bzgl. `state.current_player`), `None` bei
    /// jedem Netz ohne Punkte-Kopf. War bislang ein reiner Zwischenwert in
    /// `node_from_net_outputs` (nur für `blended_leaf_win_prob` gebraucht,
    /// danach verworfen) -- hier zusätzlich GESPEICHERT, weil der Denial-
    /// Tie-Break denselben, ohnehin schon berechneten Wert für die Wurzel-
    /// kinder braucht (KEIN zusätzlicher Netz-Forward-Pass, siehe
    /// `apply_denial_tiebreak`-Kommentar für die Kostenrechnung).
    pub(super) points_forecast: Option<f32>,
    /// Wie [`Node::points_forecast`], aber der optionale `opp_points_head`-
    /// Output (Task #28, `net.rs::has_opp_head`) -- ebenfalls ego-
    /// perspektivisch bzgl. `state.current_player` (Gegner-Punkte AUS SICHT
    /// des an DIESEM Knoten ziehenden Spielers, nicht zwingend der Wurzel-
    /// Gegner, siehe `opp_points_forecast_from_root_perspective`).
    pub(super) opp_points_forecast: Option<f32>,
    /// PREREG_points_head_plates.md (Stufe 2): roher `value_head`-Tanh-
    /// Output dieses Knotens (ego-perspektivisch bzgl. `state.current_player`,
    /// VOR jeder Blend-/Shrink-/Floor-/Plate-Shaping-Korrektur) -- exakt
    /// derselbe Rohwert, der in `node_from_net_outputs` ohnehin für
    /// `blended_leaf_win_prob` berechnet wird, hier zusätzlich GESPEICHERT
    /// statt verworfen (kein zusätzlicher Netz-Forward-Pass), analog zu
    /// [`Node::points_forecast`]/[`Node::opp_points_forecast`] oben. `None`
    /// nur, wenn der Netz-Aufruf selbst keinen Value zurückgab (Fallback-Pfad
    /// bei Eval-Fehler).
    pub(super) raw_value: Option<f32>,
    /// Gegenstueck zu [`Node::raw_value`] aus dem GEFLIPPTEN Pass
    /// (`other_pass`, `current_player` gedreht): roher `value.first()` aus
    /// Sicht des Spielers, der am Knoten NICHT am Zug ist, dieselbe
    /// Verarbeitungsstufe (vor Blend, Kalibrierung, Shrink und
    /// Zustands-Korrekturen). Abgelegt beim Bewerten, kein Zusatz-Pass.
    /// `None`, wo die Suche keinen geflippten Pass gelesen hat
    /// (`single_pass_other_val`, DFS-Blatt, Testknoten). Nur Buchhaltung fuer
    /// die Blatt-Stichprobe (par.7f, `PREREG_entity_leaf_value_calibration.md`
    /// par.6.3); beeinflusst keine Zugwahl. 8 Byte je Knoten.
    pub(super) other_raw_value: Option<f32>,
    /// PREREG_implicit_minimax_backup.md par.1 (Baier/Winands Implicit
    /// Minimax Backups): implizit-minimax-propagierter Wert JE SPIELER
    /// (gleiche Indizierung wie `leaf_value`, NICHT dieselbe Perspektiv-
    /// Konvention wie `value`/`visits` -- siehe `update_im_value_backup`-
    /// Doku). Bei Knotenerzeugung = `leaf_value` (Blatt/Neuexpansion-Fall,
    /// "v_IM = Netz-Value des Knotens"), danach bei jedem Backprop per
    /// Minimax ueber die besuchten Kinder aktualisiert -- IMMER mitgefuehrt,
    /// unabhaengig vom `MOSAIC_IMPLICIT_MINIMAX_A`-Knopf (reine Arithmetik,
    /// kein Netz-/RNG-Zugriff). Erst die Selektion (`gumbel_select_child`)
    /// entscheidet per `alpha`, ob dieser Wert das Ergebnis ueberhaupt
    /// beeinflusst.
    pub(super) im_value: [f64; 2],
    /// Blattwert JE SPIELER fuer den zweiten Akkumulator; per Konstruktion
    /// `== leaf_value` (der Seiten-Blend, der beide trennte, ist entfernt).
    pub(super) own_leaf_value: [f64; 2],
    /// Zweiter Akkumulator neben `value`: Summe von
    /// `own_leaf_value[player_who_acted]` ueber alle Besuche, im selben
    /// Backprop mitgefuehrt (kein Netzaufruf). `Q_own = own_value_sum/visits`
    /// ist der Wert des Zugs nach dem EIGENEN Siegwert, Grundlage von
    /// [`root_own_stats`] (Stichentscheid Modus 2). Reine Arithmetik, beeinflusst keine
    /// Zugwahl und kein Policy-Ziel.
    pub(super) own_value_sum: f64,
    /// Zweiter Wurzelwert (`PREREG_entity_g2_window.md` par.7,
    /// `PREREG_entity_search_generations.md` par.4j): P(Sieg) des Blatts JE
    /// SPIELER ohne jede Zustands-Korrektur (Strafleiste, Huelle, K4, K6,
    /// Plattenterme) und ohne Kalibrierung, Quelle [`leaf_win_prob`]. Nur
    /// Buchhaltung: beeinflusst keine Zugwahl und kein Policy-Ziel.
    pub(super) win_p_leaf: [f64; 2],
    /// Summe von `win_p_leaf[player_who_acted]` ueber alle Besuche, im selben
    /// Backprop wie `value` mitgefuehrt. An der Wurzel ist
    /// `win_p_sum / visits` das Feld `root_win_p` der Records.
    pub(super) win_p_sum: f64,
    /// Form-Feld (`PREREG_entity_shared_base_towers.md` par.5d): E[x] und
    /// E[x^2] der Margin-Verteilung des Blatts JE SPIELER (x = Endmargin in
    /// Punkten aus Sicht dieses Spielers), Quelle [`net_margin_leaf`]. `None`,
    /// wo kein Netz-Blatt mit den Ausgaengen `value_m1`/`value_m2` vorliegt
    /// (jedes Bestandsnetz, Rundenuebergangs-Zweige, DFS-Blatt, Wurzel von Hand);
    /// ein solcher Besuch traegt nichts bei. Nur Buchhaltung wie `win_p_leaf`.
    pub(super) margin_leaf: Option<MarginMomentsLeaf>,
    /// Summe von `margin_leaf.m1[player_who_acted]` ueber die Besuche MIT
    /// Beitrag, im selben Backprop wie `win_p_sum`.
    pub(super) margin_m1_sum: f64,
    /// Wie `margin_m1_sum`, fuer `margin_leaf.m2`.
    pub(super) margin_m2_sum: f64,
    /// Anzahl der Besuche mit Beitrag (nicht `visits`: nicht jeder Besuch
    /// traegt bei). An der Wurzel sind `margin_m1_sum / margin_n` und
    /// `margin_m2_sum / margin_n` die Record-Felder `root_margin_mean` und
    /// `root_margin_sq_mean`; bei 0 fehlen sie.
    pub(super) margin_n: u32,
    /// FS3 (`PREREG_asymmetric_selfplay.md` par.3a): NUR an der Wurzel
    /// gesetzt -- die kleinste Besuchszahl unter den Kandidaten der LETZTEN
    /// Sequential-Halving-Stufe (die Ueberlebenden, `current` am Ende von
    /// [`build_gumbel_tree_inner_for`]); bei einem einzigen Kandidaten dessen
    /// Besuche. Besuchsschwelle `n_min` von [`RootOwnStats`]. 0 an allen anderen
    /// Knoten und im PUCT-Legacy-Pfad (dann zaehlt jedes besuchte Kind).
    pub(super) halving_min_visits: u32,
    /// Klasse W, par.3b: Rolle im Zufallsknoten-Modell ([`DiceNodeKind`]).
    /// `Decision` an jedem Knoten, solange `SearchConfig::dome_dice_side`
    /// `None` ist (Bestand).
    pub(super) dice: DiceNodeKind,
    /// Klasse W, par.3b: `Some` genau an einem Knoten, dessen Plattenaktionen
    /// zur Sammelkante "Platte legen" zusammengefasst sind -- die ersetzten
    /// Aktionen mit ihren EINZELNEN Priors (maskierte Softmax), in
    /// `drafting_actions`-Reihenfolge. Daraus teilt die Wurzel ihr Policy-Ziel
    /// auf ([`push_dice_split`]); die Sammelkante selbst steht in `untried`
    /// bzw. `children` unter ihrem Stellvertreter (der Plattenaktion mit dem
    /// hoechsten Prior). `None` im Bestand.
    pub(super) dice_members: Option<Vec<(Action, f32)>>,
}

/// Klasse W, par.3b: Name der Baum-Regel fuer die W-Platten, im Lauf-Manifest
/// gemeldet (`lib.rs::engine_config_json`, Feld `dome_dice_tree_rule`).
/// Bedeutung: Sammelkante "Platte legen" mit Zufallsknoten; je Besuch wird
/// neu gewuerfelt, solange der Knoten weniger als `ceil(N^0.5)` Ausgaenge hat
/// (Progressive Widening, [`DICE_OUTCOME_WIDENING_EXPONENT`]), sonst ein
/// vorhandener Ausgang nach Besuchen wiederbesucht; gleiche Wuerfe teilen einen
/// Ausgang; erzwungene Ein-Aktions-Schritte unter dem Pin ohne eigenen Knoten
/// (par.3b1); Policy-Ziel nach Prior auf die Plattenaktions-IDs verteilt.
pub const DOME_DICE_TREE_RULE: &str = "chance_node_single_assigned_plate_forced_pin_steps_policy_split_by_prior";

/// Klasse W, Zufallsknoten im Suchbaum (`PREREG_asymmetric_selfplay.md`
/// par.3b). Interne Kanten-Art statt einer neuen oeffentlichen
/// `Action`-Variante: die Sammelkante lebt nur im Baum, nach aussen (Zugwahl,
/// Policy-Ziel, Records, `action_to_id`, Serialisierung) erscheinen weiter
/// nur echte Aktionen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum DiceNodeKind {
    /// Gewoehnlicher Entscheidungsknoten (Bestand).
    Decision,
    /// Der Knoten hinter der Sammelkante "Platte legen": Zustand = Zustand des
    /// Elternknotens (noch nichts ausgefuehrt), KEIN Netzaufruf, keine
    /// `untried`. Seine Kinder sind die Ausgaenge des Wuerfels; jeder Besuch
    /// wuerfelt neu ([`dice_chance_step`]), sein Wert ist damit der
    /// Besuchsmittelwert ueber die Ausgaenge (Erwartungswert).
    Chance,
    /// Ein Ausgang des Wuerfels: Ziehungen ausgefuehrt, Pin gesetzt, die
    /// Wuerfel-Seite waehlt darunter nur noch den Platz. Schluessel ist der
    /// Wurf selbst (Quelle mit Platte bzw. Tiefe, Rotation, Rueckgabekopf bzw.
    /// -reihenfolge); gleiche Wuerfe teilen sich diesen Knoten.
    Outcome(crate::self_play::DiceRoll),
    /// K6 (`PREREG_entity_search_generations.md` par.4, Bauentwurf K6b):
    /// Zufallsknoten hinter `DrawStackPeek`. Zustand = Zustand des
    /// Elternknotens, kein Netzaufruf; Ausgaenge sind die Typen der NEUEN
    /// obersten Platte ([`stack_chance_step`]).
    StackDrawChance,
    /// K6: Zufallsknoten hinter `StopDrawStack`; Ausgaenge sind die
    /// Vorderseiten der verdeckten gezogenen Platten.
    StackStopChance,
    /// K6: Ausgang am Ziehen, Schluessel = Typ der neuen obersten Platte.
    StackDrawOutcome(StackTop),
    /// K6: Ausgang am Aufhoeren, Schluessel = sortierte `tile_id`s der
    /// gezogenen Platten.
    StackStopOutcome(Vec<usize>),
}

/// K6: Typ der obersten Stapelplatte nach einer Ziehung (Ausgang am Ziehen).
/// Die Rueckseite der obersten Platte ist oeffentlich (`dome_stack_top_type`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StackTop {
    Special,
    Wild,
    Empty,
}

impl crate::search_common::SearchNode for Node {
    fn parent(&self) -> Option<usize> { self.parent }
    fn children(&self) -> &[usize] { &self.children }
    fn terminal(&self) -> bool { self.terminal }
}

/// Baut die priorisierte Kandidatenliste (Kind-Aktionen + Priors) für einen
/// Nicht-Terminal-Knoten aus den rohen Netz-Logits + Moon-Head-Scores. Reine
/// Funktion (kein `Net`-Aufruf) – direkt mit synthetischen Logits testbar.
/// Gibt `(sortierte Kandidaten, Basis-Aktionszahl VOR Moon-Order-Expansion)`
/// zurück; letzteres bleibt für den DFS-Solver-Blattwert unverändert.
///
/// `moon_order_variants` (`PREREG_moon_stack_order.md` par.4): `1` = Bestand
/// (Fan-out, siehe unten), `0` = nur die kanonische Restreihenfolge, also
/// genau ein Kandidat je (Farbe, Reihe) wie im Heuristik-Pfad. Bei `1` ist
/// der Ablauf bitidentisch zum Zustand vor dem Knopf -- der Zweig unten wird
/// unveraendert betreten. `2` (par.9, Stufe 3) verhaelt sich HIER exakt wie
/// `0`: die Reihenfolge ist kein Alternativzug mehr, sondern ein
/// Folgeschritt, und wird nach der Zugwahl von [`moon_order_post_search`]
/// bestimmt.
pub(super) fn build_untried_actions(
    state: &GameState,
    logits: &[f32],
    moon_scores: &[f32; 5],
    skip_cutoff: bool,
    moon_order_variants: u8,
) -> (Vec<(Action, f32)>, usize) {
    let (acts, n, _members) =
        build_untried_actions_dice(state, logits, moon_scores, skip_cutoff, moon_order_variants, None, None);
    (acts, n)
}

/// Test-Einstieg (K2-Abnahmen, `stack_stop_tests.rs`): Wurzel-Priors wie an
/// der Wurzel (`skip_cutoff`), Mond-Scores 0, Bestandsknopf.
#[cfg(test)]
pub(crate) fn untried_priors_for_test(state: &GameState, logits: &[f32]) -> Vec<(Action, f32)> {
    build_untried_actions(state, logits, &[0.0; 5], true, MOON_ORDER_VARIANTS_DEFAULT).0
}

/// Gilt an diesem Zustand die Zusammenfassung der Plattenaktionen zu EINER
/// Kante (Klasse W, `PREREG_asymmetric_selfplay.md` par.3b)? Die Wuerfel-Seite
/// zieht, Drafting, und `self_play::dome_dice_open_state` (Runde 1..4, kein
/// Teilzug offen, kein Pin) -- derselbe Zustandsteil wie beim Ausloeser der
/// echten Partie (`self_play::dome_dice_triggers`). par.5d: `last_round` ist
/// die Rundengrenze der Wuerfelphase (`SearchConfig::dome_dice_last_round`);
/// in spaeteren Runden zieht die W-Seite auch im Baum normal.
pub(crate) fn dome_dice_chance_applies(state: &GameState, dice_side: Option<usize>, last_round: Option<u32>) -> bool {
    dice_side == Some(state.current_player)
        && state.phase == Phase::Drafting
        && crate::self_play::dome_dice_open_state(state, last_round)
}

/// [`build_untried_actions`] mit Klasse W (par.3b): bei
/// [`dome_dice_chance_applies`] werden alle `ChooseDomeSlot`- und
/// `DrawStackPeek`-Kandidaten VOR Sortierung und Cutoff durch EINEN Eintrag
/// ersetzt -- Stellvertreter ist die Plattenaktion mit dem hoechsten Prior
/// (erste bei Gleichstand), Prior = Summe der ersetzten Priors nach der
/// maskierten Softmax (fuer Gumbel an der Wurzel ist `ln` davon genau der
/// logsumexp der ersetzten Logits minus derselben Normierung). Der dritte Wert
/// sind die ersetzten Aktionen mit ihren Einzelpriors (`Node::dice_members`),
/// `None` ohne Zusammenfassung. Bei `dice_side = None` ist der Ablauf
/// unveraendert der Bestand. `dice_last_round`: Rundengrenze der Wuerfelphase
/// (par.5d, `None` = keine).
pub(super) fn build_untried_actions_dice(
    state: &GameState,
    logits: &[f32],
    moon_scores: &[f32; 5],
    skip_cutoff: bool,
    moon_order_variants: u8,
    dice_side: Option<usize>,
    dice_last_round: Option<u32>,
) -> (Vec<(Action, f32)>, usize, Option<Vec<(Action, f32)>>) {
    let base_actions = drafting_actions(state);
    let n = base_actions.len();
    // Direkter Action→ID-Match statt JSON-Umweg (Performance, externer
    // Hinweis Abschnitt D, 2026-07-20) -- heißester Aufruf in
    // `build_untried_actions` (pro legaler Aktion pro Knoten), siehe
    // `self_play::action_to_id_direct`-Kommentar für die Parität-Absicherung.
    let ids: Vec<usize> = base_actions.iter().map(|a| crate::self_play::action_to_id_direct(state, a)).collect();

    // WICHTIG: Maskierte Softmax NUR über die EINDEUTIGEN legalen Aktions-IDs –
    // exakt wie das Training (masked log_softmax). Mehrere Moon-Order-Varianten
    // derselben Basis-Aktion teilen sich eine ID; würden sie hier dupliziert
    // eingehen, bekäme diese ID fälschlich mehrfaches Gewicht. Seit Baustein B
    // (zweistufiger Kuppel-Suchknoten) ist das die EINZIGE verbleibende
    // ID-Kollabierung -- Kuppel-Slot/Rotation haben jetzt eigene, nicht
    // kollabierte IDs (siehe features.rs::action_to_id), brauchen also keine
    // separate Prior-Faktorisierung mehr.
    let mut unique_ids: Vec<usize> = ids.clone();
    unique_ids.sort_unstable();
    unique_ids.dedup();
    // K2: `policy_logit_for_id` gibt einem 414er-Netz fuer "aufhoeren" (414)
    // das virtuelle Logit; fuer jede andere ID ist es `logits.get(id)` wie bisher.
    let legal_logits: Vec<f32> = unique_ids
        .iter()
        .map(|&id| policy_logit_for_id(state, logits, id))
        .collect();
    let base_probs = softmax(&legal_logits);
    let p_base: HashMap<usize, f32> = unique_ids.into_iter().zip(base_probs).collect();

    // Kandidaten: SmallFactorySun mit ≥2 Restfliesen → alle eindeutigen Moon-
    // Order-Permutationen, Prior = P(Basis) × P(Order | Plackett-Luce). Alle
    // anderen Aktionen unverändert 1:1.
    //
    // `PREREG_moon_stack_order.md` par.4: bei `moon_order_variants == 0` wird
    // der Zweig gar nicht betreten -- jede Aktion faellt in den 1:1-Pfad
    // darunter und behaelt die KANONISCHE Restreihenfolge, die
    // `game::drafting_actions` schon mitbringt (`validation.rs::
    // generate_valid_moves` filtert `sun_tiles` in Fabrik-Reihenfolge). Genau
    // die eine Reihenfolge, die auch der Heuristik-Pfad spielt.
    //
    // par.9 (Stufe 3): `2` faellt in DENSELBEN 1:1-Pfad. Die Bedingung ist
    // deshalb bewusst `== MOON_ORDER_VARIANTS_DEFAULT` und nicht mehr
    // `!= 0` -- nur der Bestandswert `1` faechert auf. Damit ist die
    // Kandidatenzahl bei `2` Zug fuer Zug die von `0`, und der A/B "2 gegen
    // 0" misst die Reihenfolge ALLEIN, ohne Verdraengung im Wurzelfenster.
    let mut acts: Vec<(Action, f32)> = Vec::with_capacity(base_actions.len());
    for (act, id) in base_actions.into_iter().zip(ids.into_iter()) {
        let base_p = *p_base.get(&id).unwrap_or(&0.0);
        if let Action::Stone(m) = &act {
            // Weg A (`PREREG_moon_stack_order.md` par.12.6): spielt diese Seite
            // mit dem eigenen ENTSCHEIDUNGSKNOTEN, gibt es hier nichts
            // aufzufaechern -- alle Permutationen wuerden auf denselben
            // Folgezustand (offener Knoten) fuehren und nur Wurzelbreite
            // fressen. Die Reihenfolge entscheidet dann der Knoten. Bei
            // ausgeschaltetem Tor ist die Bedingung `true` und der Zweig exakt
            // der Bestand.
            if !crate::game::moon_order_node_applies(state, m)
                && moon_order_variants == MOON_ORDER_VARIANTS_DEFAULT
                && m.take.source == TakeSource::SmallFactorySun
                && m.take.moon_order.len() >= 2
            {
                let variants = unique_moon_orders(&m.take.moon_order);
                let pl: Vec<f64> =
                    variants.iter().map(|seq| plackett_luce_prob(moon_scores, seq)).collect();
                let pl_sum: f64 = pl.iter().sum::<f64>().max(1e-12);
                for (seq, p) in variants.into_iter().zip(pl.into_iter()) {
                    let mut mm = m.clone();
                    mm.take.moon_order = seq;
                    acts.push((Action::Stone(mm), base_p * (p / pl_sum) as f32));
                }
                continue;
            }
        }
        acts.push((act, base_p));
    }
    // Klasse W (par.3b): Sammelkante "Platte legen" an der Stelle der ersten
    // Plattenaktion. Nur bei gesetzter Wuerfel-Seite ueberhaupt geprueft.
    let dice_members: Option<Vec<(Action, f32)>> = if dome_dice_chance_applies(state, dice_side, dice_last_round) {
        let members: Vec<(Action, f32)> =
            acts.iter().filter(|(a, _)| crate::self_play::is_dome_plate_action(a)).cloned().collect();
        match acts.iter().position(|(a, _)| crate::self_play::is_dome_plate_action(a)) {
            None => None,
            Some(first_pos) => {
                let sum = members.iter().map(|(_, p)| *p as f64).sum::<f64>() as f32;
                let mut rep = &members[0];
                for m in &members[1..] {
                    if m.1 > rep.1 {
                        rep = m;
                    }
                }
                let rep_action = rep.0.clone();
                acts.retain(|(a, _)| !crate::self_play::is_dome_plate_action(a));
                acts.insert(first_pos.min(acts.len()), (rep_action, sum));
                Some(members)
            }
        }
    } else {
        None
    };
    acts.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    // Policy-Masse-Cutoff: nur den minimalen Präfix behalten, dessen kumulierte
    // Priors POLICY_MASS_CUTOFF erreichen – der Rest (Long Tail) wird verworfen,
    // BEVOR er je ein Kandidat für Widening werden kann. Mindestens 1 Aktion
    // bleibt immer erhalten (auch wenn ihr eigener Prior schon >= Cutoff ist).
    //
    // `skip_cutoff` (externer Bugfix-Hinweis, Fund 4, 2026-07-20): an der
    // WURZEL ausgesetzt (siehe `make_node`s `parent.is_none()`-Aufruf) --
    // Dirichlet-Root-Noise (`build_net_tree`) wird sonst erst NACH diesem
    // Cutoff auf den bereits verkleinerten Präfix gemischt, wodurch Aktionen
    // jenseits der 95%-Masse im Self-Play NIE exploriert werden können (kein
    // AlphaZero-Standardverhalten: Root-Noise soll JEDER legalen Aktion eine
    // Explorations-Chance geben). Nur an der Wurzel relevant -- der
    // Progressive-Widening-Cap (`MAX_ACTIONS + WIDEN_FACTOR·√N`, siehe
    // `build_net_tree`) verhindert weiterhin, dass der Long Tail tatsächlich
    // durchgehend expandiert wird, auch ohne den harten Cutoff hier.
    if skip_cutoff {
        return (acts, n, dice_members);
    }
    let mut cum = 0.0f64;
    let mut keep = acts.len();
    for (i, (_, p)) in acts.iter().enumerate() {
        cum += *p as f64;
        if cum >= POLICY_MASS_CUTOFF {
            keep = i + 1;
            break;
        }
    }
    acts.truncate(keep.max(1));
    (acts, n, dice_members)
}

/// Erzeugt einen Knoten: Netz-Forward → Child-Priors (untried) + Blattwert
/// (per `ACTIVE_LEAF`: DFS-Solver oder Netz-Value).
///
/// Task #88 (Hybrid-Suche, kausaler Kopf-Test): `net_value` erlaubt ein
/// ZWEITES Netz für Blattwerte (Value+Points), waehrend `net_policy` weiter
/// die Priors (Policy-Logits) UND die Moon-Order (`moon`, policy-artig)
/// liefert -- siehe Modul-weite Erklaerung bei `net_search_drafting_action_
/// hybrid`. `net_value = None` (alle bisherigen Aufrufstellen) heisst
/// "gleiches Netz fuer beides" -- intern per `std::ptr::eq`-Kurzschluss
/// GENAU der alte Einzel-Netz-Codepfad (ein `eval`/`eval_pair`-Aufruf liefert
/// Policy UND Value zusammen), damit dieser Fall BYTE-IDENTISCH zum
/// Vor-Task-#88-Verhalten bleibt (Paritätstest siehe Testmodul unten:
/// `hybrid_search_with_equal_nets_matches_plain_search`). Nur wenn
/// `net_value` auf ein ANDERES Netz zeigt, greift der separate Hybrid-Pfad
/// (ein Batch=1-Policy-Pass + ein eigener Value-Pass/-Paar).
pub(super) fn make_node<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: GameState,
    parent: Option<usize>,
    parent_state: Option<&GameState>,
    action: Option<Action>,
    prior: f32,
    player_who_acted: usize,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Node {
    // Wurzel: Tiefe 0; jeder Knoten mit Elternknoten, dessen Tiefe der Aufrufer
    // nicht kennt, zaehlt als Wurzelkind (Tiefe 1). Tiefere Aufrufer nehmen
    // [`make_node_at`] mit [`child_ply`].
    let ply = u32::from(parent.is_some());
    make_node_at(
        net_policy, net_value, state, parent, parent_state, action, prior, player_who_acted, rng, search_config, ply,
    )
}

/// Tiefe (in Plies, siehe [`SearchConfig::two_pass_max_depth`]) eines Knotens,
/// der unter `parent` mit dem Akteur `actor` angelegt wird: Zahl der Laeufe
/// gleichen Akteurs auf dem Pfad Wurzel -> Kind. Die Wurzel selbst hat Tiefe 0
/// und steht nie hier; ein Kind der Wurzel ist immer Tiefe 1. Der Akteur einer
/// Kante ist `player_who_acted` ihres Zielknotens (Zufallsknoten und ihre
/// Ausgaenge tragen den Zieher des Elternzustands und beginnen damit keinen
/// neuen Lauf).
pub(super) fn child_ply(nodes: &[Node], parent: usize, actor: usize) -> u32 {
    let mut runs = 1u32;
    let mut last = actor;
    let mut cur = parent;
    while nodes[cur].parent.is_some() {
        let a = nodes[cur].player_who_acted;
        if a != last {
            runs += 1;
        }
        last = a;
        cur = nodes[cur].parent.unwrap_or(0);
    }
    runs
}

/// [`make_node`] mit ausdruecklicher Tiefe `ply` des neuen Knotens (nur fuer
/// `two_pass_max_depth` relevant).
#[allow(clippy::too_many_arguments)]
pub(super) fn make_node_at<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: GameState,
    parent: Option<usize>,
    parent_state: Option<&GameState>,
    action: Option<Action>,
    prior: f32,
    player_who_acted: usize,
    rng: &mut R,
    search_config: &SearchConfig,
    ply: u32,
) -> Node {
    let terminal = state.phase != Phase::Drafting;
    // `points` fließt bei ACTIVE_LEAF=Net jetzt in `blended_leaf_win_prob` mit
    // ein (KataGo-Stil Score-Utility, siehe `POINTS_UTILITY_WEIGHT`-Kommentar).
    //
    // Paket 1 (Inferenz-Batching, 2026-07-22): bei ACTIVE_LEAF=Net UND
    // `search_config.single_pass_other_val=false` (E1-Knopf aus, Bestand)
    // braucht dieser Knoten ohnehin einen zweiten
    // Forward-Pass für `other_val` (geflippte Perspektive, siehe weiter unten)
    // -- `Net::eval_pair` fasst Mover- und Gegner-Pass zu EINEM Batch=2-
    // ONNX-Aufruf zusammen statt zwei sequenzieller Batch=1-Aufrufe (Parität
    // siehe `net.rs::eval_pair_matches_two_single_evals`). Policy-Logits/
    // Moon-Scores werden nur aus dem Mover-Pass gebraucht -- die geflippte
    // Perspektive dient ausschließlich `other_val`, siehe `other_pass` unten.
    //
    // Task #11 Phase 2 (M3.5): Feature-Erzeugung läuft PRO NETZ
    // (`crate::features::features_for_net`), nicht mehr global VOR der
    // Verzweigung -- im Hybrid-Pfad (`same_net=false`) können `net_policy`
    // und `net_value` unterschiedliche Layouts haben (z.B. ein 2D- und ein
    // flaches Modell im selben Vergleich), ein einzelner geteilter
    // Feature-Puffer wäre für mindestens eines der beiden Netze falsch.
    // E1 (`PREREG_evaluator_pretests.md` par.5a): der Knopf DIESER Seite
    // entscheidet, ob der geflippte Pass ueberhaupt laeuft. Bei `true` faellt
    // der Batch-2-Aufruf weg -- das ist der Kostengewinn des Knopfs.
    let need_other_pass = ACTIVE_LEAF == LeafEval::Net && !search_config.single_pass_at(ply);
    let same_net = net_value.is_none_or(|v| std::ptr::eq(v, net_policy));
    // Task #28: `_ex`-Varianten statt `eval`/`eval_pair` -- lesen zusaetzlich
    // den optionalen `opp_points`-Kopf (leer bei jedem Netz ohne den Kopf),
    // sonst BYTE-IDENTISCH (gleiche Extraktion von logits/value/moon/points).
    // Ownership-Verbraucher Teil 1: `ownership` kommt IMMER aus dem
    // Mover-Pass (deckt beide Spielerhaelften ab, siehe `net_leaf_eval`).
    let (logits, value, moon, points, opp_points, ownership, other_pass) = if same_net {
        // Unveraendert gegenueber vor Task #88 (Paritaets-Codepfad).
        let net = net_policy;
        let feats = crate::profiling::timed(crate::profiling::note_features_ns, || {
            crate::features::features_for_net(net, &state)
        });
        if need_other_pass {
            crate::profiling::note_gamestate_clone();
            note_other_pass();
            let mut flipped = state.clone();
            flipped.current_player = 1 - state.current_player;
            let other_feats = crate::features::features_for_net(net, &flipped);
            // Task #81: Batch=2 (`eval_pair`). Weg V (Verschraenkung,
            // `net_batcher.rs`): `try_batched_pair_ex` versucht ZUERST den
            // registrierten Sammel-Faden -- `None` (Knopf aus ist der
            // Default) faellt byte-identisch auf den bisherigen synchronen
            // `eval_pair_ex`-Aufruf zurueck. Dies ist der DOMINANTE
            // Netz-Aufrufpfad (`same_net=true`, `need_other_pass=true` bei
            // `USE_GUMBEL_SEARCH=true`/`single_pass_other_val=false`, dem heutigen
            // Produktions-Stand) -- die eigentliche Ziel-Stelle der
            // Verschraenkung.
            let (
                (logits, value, moon, points, opp_points, ownership),
                (_o_logits, o_value, _o_moon, o_points, o_opp_points, _o_ownership),
            ) = match try_batched_pair_ex(net, &feats, &other_feats, points_utility_w()) {
                Some(pair) => pair,
                None => crate::profiling::timed_net_eval(2, || {
                    net.eval_pair_ex(&feats, &other_feats).unwrap_or_else(|_| {
                        note_net_eval_failure(); // A1
                        (
                            (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
                            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
                        )
                    })
                }),
            };
            (logits, value, moon, points, opp_points, ownership, Some((o_value, o_points, o_opp_points)))
        } else {
            // Task #81: Batch=1.
            let (logits, value, moon, points, opp_points, ownership) =
                crate::profiling::timed_net_eval(1, || {
                    net.eval_ex(&feats).unwrap_or_else(|_| {
                        note_net_eval_failure(); // A1
                        (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new())
                    })
                });
            (logits, value, moon, points, opp_points, ownership, None)
        }
    } else {
        // Task #88 Hybrid-Pfad: Policy/Moon von `net_policy` (EIN Batch=1-
        // Pass, kein Gegner-Pass noetig -- Priors sind rein EGO-
        // perspektivisch), Value/Points von `net_value` (Mover+Gegner-Pass
        // wie im Nicht-Hybrid-Fall, siehe `net_leaf_eval`-Kommentar).
        // Task #11 Phase 2 (M3.5): jeweils EIGENER, netz-spezifischer
        // Feature-Puffer -- `net_policy` und `net_value` koennen
        // unterschiedliche Layouts haben.
        let net_value = net_value.expect("same_net=false impliziert Some(..)");
        let feats_policy = crate::profiling::timed(crate::profiling::note_features_ns, || {
            crate::features::features_for_net(net_policy, &state)
        });
        let (logits, _p_value, moon, _p_points) = crate::profiling::timed_net_eval(1, || {
            net_policy.eval(&feats_policy).unwrap_or_else(|_| {
                note_net_eval_failure(); // A1
                (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new())
            })
        });
        if need_other_pass {
            crate::profiling::note_gamestate_clone();
            note_other_pass();
            let mut flipped = state.clone();
            flipped.current_player = 1 - state.current_player;
            let feats_value = crate::features::features_for_net(net_value, &state);
            let other_feats_value = crate::features::features_for_net(net_value, &flipped);
            let (
                (_v_logits, value, _v_moon, points, opp_points, ownership),
                (_o_logits, o_value, _o_moon, o_points, o_opp_points, _o_ownership),
            ) = crate::profiling::timed_net_eval(2, || {
                net_value.eval_pair_ex(&feats_value, &other_feats_value).unwrap_or_else(|_| {
                    note_net_eval_failure(); // A1
                    (
                        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
                        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
                    )
                })
            });
            (logits, value, moon, points, opp_points, ownership, Some((o_value, o_points, o_opp_points)))
        } else {
            let feats_value = crate::features::features_for_net(net_value, &state);
            let (_v_logits, value, _v_moon, points, opp_points, ownership) = crate::profiling::timed_net_eval(1, || {
                net_value.eval_ex(&feats_value).unwrap_or_else(|_| {
                    note_net_eval_failure(); // A1
                    (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new())
                })
            });
            (logits, value, moon, points, opp_points, ownership, None)
        }
    };

    let mut node = node_from_net_outputs(
        net_policy, net_value, state, parent, parent_state, action, prior, player_who_acted, terminal,
        logits, value, moon, points, opp_points, ownership, other_pass, rng, search_config,
    );
    // par.4i-d ST: ohne Kontext (Bestand) kehrt der Aufruf sofort zurueck.
    apply_tiling_leaf_enumeration(&mut node, net_policy, net_value, need_other_pass, parent_state, rng, search_config);
    node
}

/// Baut einen [`Node`] aus BEREITS BERECHNETEN Netz-Rohausgaben
/// (`logits`/`value`/`moon`/`points`/`other_pass`) -- reine Extraktion aus
/// `make_node` (Perf-Auftrag, 2026-08-02: Gumbel-Wurzel-Kandidaten-
/// Buendelung), KEINE Verhaltensaenderung: `make_node` ruft dies direkt im
/// Anschluss an seinen eigenen (unveraendert EINZELNEN) Netz-Eval-Block auf.
/// Der Sinn der Trennung: fuer eine GEBUENDELTE Wurzel-Kandidaten-Expansion
/// (`batched_expand_root_candidates` unten) werden die Netz-Rohausgaben
/// FUER ALLE KANDIDATEN GEMEINSAM per `Net::eval_batch` berechnet (EIN
/// ONNX-Aufruf statt `m_prime` einzelner) -- die eigentliche Knoten-
/// Konstruktion (Blattwert-Blending, Value-Shrink, Floor-/Plate-Shaping,
/// `build_untried_actions`, ...) bleibt dabei UNVERAENDERT dieselbe Funktion
/// wie im unbatchten Pfad, angewandt auf JEDEN Kandidaten einzeln -- kein
/// Doppelpflege-Risiko zwischen zwei Kopien derselben Logik.
#[allow(clippy::too_many_arguments)]
pub(super) fn node_from_net_outputs<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: GameState,
    parent: Option<usize>,
    parent_state: Option<&GameState>,
    action: Option<Action>,
    prior: f32,
    player_who_acted: usize,
    terminal: bool,
    logits: Vec<f32>,
    value: Vec<f32>,
    moon: Vec<f32>,
    points: Vec<f32>,
    // Task #28: optionaler Gegner-Punkte-Kopf, leer bei jedem Netz ohne
    // `opp_points`-Output -- `other_pass`s 3. Tupel-Element ist das
    // Gegenstueck aus der geflippten Perspektive.
    opp_points: Vec<f32>,
    // Ownership-Verbraucher Teil 1: rohe Kopf-LOGITS des Mover-Passes
    // (`[0:36]` ich, `[36:72]` Gegner; 140 breit bei Konjunktions-Netzen,
    // der Verbraucher liest nur die ersten 72). Leer bei jedem Netz ohne den
    // Kopf. Bewusst KEIN Gegenstueck in `other_pass` -- die Karte deckt
    // beide Spielerhaelften schon ab.
    ownership: Vec<f32>,
    other_pass: Option<(Vec<f32>, Vec<f32>, Vec<f32>)>,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Node {
    let mut moon_scores = [0f32; 5];
    for (i, s) in moon.iter().take(5).enumerate() {
        moon_scores[i] = *s;
    }
    // Cutoff ausgesetzt (siehe `build_untried_actions`-Kommentar zu
    // `skip_cutoff`, Fund 4) an der Wurzel (`parent.is_none()`, unabhängig
    // davon, ob Root-Noise gerade aktiv ist) -- UND (Paket 2, mctx-Treue
    // Tiefe-≥1-Auswahl, 2026-07-22) an JEDEM Knoten, wenn `USE_GUMBEL_SEARCH`
    // aktiv ist: die neue `gumbel_select_child`-Auswahlregel entscheidet
    // selbst über children ∪ untried, ohne einen vorab gekappten Long Tail zu
    // brauchen -- der PUCT-Legacy-Pfad (`USE_GUMBEL_SEARCH=false`) bleibt
    // unverändert nur an der Wurzel ausgesetzt (sein eigener Widening-Cap in
    // `build_net_tree` bremst dort weiterhin, wie bisher).
    let skip_cutoff = parent.is_none() || USE_GUMBEL_SEARCH;
    let (untried, n_actions, dice_members) = if terminal {
        (Vec::new(), 0, None)
    } else {
        build_untried_actions_dice(
            &state,
            &logits,
            &moon_scores,
            skip_cutoff,
            // `PREREG_moon_stack_order.md` par.4: der Wirkort des Knopfs.
            // Default 1 = Fan-out wie bisher, bitidentisch.
            search_config.moon_order_variants,
            // Klasse W (par.3b): `None` = Bestand, keine Zusammenfassung.
            search_config.dome_dice_side,
            // par.5d: Rundengrenze der Wuerfelphase, `None` = keine.
            search_config.dome_dice_last_round,
        )
    };

    // Blattwert: unabhängige Pro-Spieler-Werte. Das Netz liefert einen
    // EGO-perspektivischen Wert (die Input-Features hängen von
    // `state.current_player` ab, siehe features.rs/state_to_tensor) – für
    // den jeweils ANDEREN Spieler braucht es deshalb einen zweiten
    // Forward-Pass mit geflipptem `current_player`, nicht einfach `1-wert`.
    // Blatt-Stichprobe ([`Node::other_raw_value`]): roher Wert des geflippten
    // Passes, dieselbe Quellenwahl wie `other_p` unten (geflippter Pass nur bei
    // `single_pass_other_val = false`). Vor dem `match`, weil der
    // `ProcessWide`-Zweig `other_pass` verbraucht. Reines Auslesen.
    let other_raw_value = match &other_pass {
        Some((o_value, _, _)) => o_value.first().copied(),
        None => None,
    };
    let (leaf_value, own_leaf_value, win_p_leaf, margin_leaf) = match ACTIVE_LEAF {
        LeafEval::Net => {
            // Zweiter Wurzelwert: P(Sieg) je Spieler aus den rohen Ausgaengen,
            // VOR jeder Korrektur (siehe `leaf_win_prob`). Gegner-Perspektive aus
            // dem geflippten Pass, ohne ihn (E1) 1 - Mover.
            let mover_p = leaf_win_prob(&value);
            let other_p = match &other_pass {
                Some((o_value, _, _)) => leaf_win_prob(o_value),
                None => 1.0 - mover_p,
            };
            let net_win_p = if state.current_player == 0 { [mover_p, other_p] } else { [other_p, mover_p] };
            // Form-Feld (par.5d): Margin-Momente je Spieler, dieselbe Quellenwahl
            // wie `net_win_p` (geflippter Pass, ohne ihn die Mover-Zeile mit
            // negiertem E[x]). Ohne die Ausgaenge `None`.
            let net_margin = net_margin_leaf(
                leaf_margin_moments(&value),
                match &other_pass {
                    Some((o_value, _, _)) => Some(leaf_margin_moments(o_value)),
                    None => None,
                },
                state.current_player,
            );
            let (today_value, own_today_value): ([f64; 2], Option<[f64; 2]>) = {
                {
                    let mover_val = blended_leaf_win_prob(&value, &points, &opp_points);
                    // E1: `other_pass` ist genau dann `None`, wenn der Aufrufer mit
                    // demselben `search_config` den geflippten Pass ausgelassen hat
                    // (`make_node`, `batched_expand_root_candidates`).
                    let has_other_pass = other_pass.is_some();
                    let other_val = match other_pass {
                        None => 1.0 - mover_val,
                        // `other_pass` wurde oben bereits per `eval_pair` MIT dem
                        // Mover-Pass zusammen berechnet (Paket 1) -- hier nur noch
                        // auslesen, kein zweiter Forward-Pass mehr nötig.
                        Some((o_value, o_points, o_opp_points)) => {
                            blended_leaf_win_prob(&o_value, &o_points, &o_opp_points)
                        }
                    };
                    // Perspektiven-/OOD-Audit (siehe Modul-Kommentar oben) -- nur
                    // aussagekräftig, wenn `other_val` ein ECHTER zweiter Forward-Pass
                    // ist (bei `single_pass_other_val=true` wäre die Divergenz trivial 0,
                    // per Konstruktion, keine echte Information).
                    if has_other_pass {
                        record_perspective_divergence(state.round_number, mover_val, other_val);
                    }
                    // par.12b Stufe 2, Arm S: nullsummen-konsistente Mittelung der beiden
                    // Paesse, direkt hinter dem Blend und VOR Rundenskala und
                    // Zustands-Korrekturen (beide erhalten die Summe 1). Die Divergenz
                    // oben wird auf den ROHEN Werten gezaehlt.
                    let (mover_val, other_val) = if search_config.two_pass_symmetric && has_other_pass {
                        symmetric_pair(mover_val, other_val)
                    } else {
                        (mover_val, other_val)
                    };
                    let today_value =
                        if state.current_player == 0 { [mover_val, other_val] } else { [other_val, mover_val] };
                    (today_value, None)
                }
            };

            // Die Zustands-Korrekturen unten als Closure (EINE Kette, ein
            // Aufruf).
            let shape_leaf = |mut today_value: [f64; 2]| -> [f64; 2] {
            // K1 (PREREG_saturating_score_utility.md par.14.3): re-zentrierte
            // Margen-Utility ADDITIV direkt hinter dem Rueckgabewert von
            // `blended_leaf_win_prob` (`U = clamp(wr + u, 0, 1)`), VOR
            // Shrinkage und den Zustands-Additiven. Bei `c == 0` (Default)
            // wird der Block KOMPLETT uebersprungen: byte-identisch.
            if search_config.score_utility_c != 0.0 {
                today_value = apply_score_utility(today_value, &state, &points, &opp_points, search_config);
            }

            // Task #78 (v12c Shrinkage) -- NACH blended_leaf_win_prob (oben),
            // aber VOR dem Floor-Shaping-Additiv (unten): das exakte
            // Floor-Signal ist eine reine State-Funktion und soll NICHT durch
            // die Netz-Unsicherheits-Schrumpfung gedämpft werden, nur der
            // rohe Netz-Blattwert selbst. Bei `VALUE_SHRINK_ENABLED=false`
            // (Standard) exakte Identität.
            today_value = apply_value_shrink(today_value, state.round_number);

            // Exakte Floor-Straf-Korrektur (siehe `floor_shaping_delta`-Kommentar) --
            // reine State-Funktion, kein Netz-Forward-Pass, direkt additiv auf
            // beide Perspektiven (Nullsummen-Charakter wie beim own-opp-Value-Ziel
            // bei `opp_bias=1.0`; siehe `floor_shaping_delta_ego`-Kommentar fuer
            // Eskalationsstufe E2 -- ab `opp_bias!=1.0` KEIN Nullsummen-Additiv
            // mehr, jeder Spieler bekommt seinen eigenen, asymmetrisch
            // gewichteten own-minus-bias*opp-Anteil).
            // par.4f Arm H2: das Gewicht kommt je Seite aus der Spec
            // (`SearchConfig::floor_shaping_w`, ohne Feld der Env-Wert).
            let opp_bias = floor_shaping_opp_bias();
            let (floor_shift0, floor_shift1) = if opp_bias == 1.0 {
                // Bestand, UNVERAENDERTER Rechenweg (kein zusaetzlicher
                // Rundungsschritt) -- `today_value[1] -= shift` ist bit-identisch
                // zu `today_value[1] += (-shift)` (IEEE754-Negation ist exakt).
                let shift = search_config.floor_shaping_w * floor_shaping_delta(&state).tanh();
                (shift, -shift)
            } else {
                // E2: pro Spieler eigener own-minus-opp_bias*opp-Anteil, siehe
                // `floor_shaping_delta_ego`.
                let w = search_config.floor_shaping_w;
                let d0 = floor_shaping_delta_ego(&state, 0, opp_bias);
                let d1 = floor_shaping_delta_ego(&state, 1, opp_bias);
                (w * d0.tanh(), w * d1.tanh())
            };
            today_value[0] = (today_value[0] + floor_shift0).clamp(0.0, 1.0);
            today_value[1] = (today_value[1] + floor_shift1).clamp(0.0, 1.0);

            // Langreihen-Initiierungs-Additiv (PREREG_long_row_payoff.md
            // par.3/B1) -- reine State-Funktion wie das Floor-Shaping, direkt
            // danach, gleiche Bauform. Bei `w == 0.0` (Default) wird der Block
            // KOMPLETT uebersprungen: keine zusaetzliche Rechnung, keine
            // Rundungsdifferenz, byte-identisches Bestandsverhalten.
            let lr_w = search_config.long_row_init_shaping_w;
            if lr_w != 0.0 {
                // Nullsummen wie beim Floor-Term bei `opp_bias == 1.0`:
                // `long_row_init_delta(state, 1) == -long_row_init_delta(state, 0)`
                // per Konstruktion, deshalb EIN `tanh` und Negation (IEEE754-
                // Negation ist exakt, kein zweiter Rundungsschritt).
                let shift = lr_w * long_row_init_delta(&state, 0).tanh();
                today_value[0] = (today_value[0] + shift).clamp(0.0, 1.0);
                today_value[1] = (today_value[1] - shift).clamp(0.0, 1.0);
            }

            // K3 (e), PREREG_geometric_envelope.md par.8.2: Huellen-Potential
            // `C_HULL * tanh(w_e(Runde) * (H(Brett 0) - H(Brett 1)))`, reine
            // Zustandsfunktion, Nullsumme, gleiche Bauform wie Floor- und
            // Langreihen-Term. Bei `C_HULL == 0` (Default) KOMPLETT
            // uebersprungen: byte-identisch. In Runde 5 ist `w_e = 0`
            // (Auflage par.4.1: der exakte Loeser bekommt nichts).
            let env_c = search_config.envelope_search_c;
            if env_c != 0.0 {
                // Projektions-Modus (par.8.7/8.9): 0 Raster, 1 Musterreihen,
                // 2 Erreichbarkeit, 3 Ownership-Kopf (`ownership` = rohe Logits
                // des Mover-Passes, ego = `state.current_player`).
                // Huellenform (par.8.15 Teil B): 1 = Dreieck (Bestand, bitidentisch),
                // 2 = plus zweite Zelle der Zeile 6. Ein ungueltiger Wert kann hier
                // nicht ankommen (Spec-Parser und Env-Getter pruefen), der Fallback
                // ist das Dreieck. K5 (special_tile_yield par.9): `special_row6_w`,
                // bei 0 wird der Zweig uebersprungen. Zell-Knoepfe par.12c
                // (`dead_cell_w` K3-D, `out_wild_w` Jokerfeld-Regel): sind
                // BEIDE 0, wird ihr Zweig in `search_shift_state` gar nicht
                // betreten -- bitidentisch.
                let hull_form = crate::envelope::HullForm::from_u8(search_config.envelope_hull_form)
                    .unwrap_or(crate::envelope::HullForm::Triangle);
                let shift = crate::envelope::search_shift_state(
                    &state, env_c, &search_config.envelope_profile, &ownership,
                    search_config.envelope_projection_mode,
                    search_config.envelope_flush_w,
                    search_config.special_row6_w,
                    hull_form,
                    search_config.dead_cell_w,
                    search_config.out_wild_w,
                );
                today_value[0] = (today_value[0] + shift).clamp(0.0, 1.0);
                today_value[1] = (today_value[1] - shift).clamp(0.0, 1.0);
            }

            // K4 (PREREG_round_estimate_leaf_term.md par.3, Skala par.4
            // Variante (a), eingetaktet par.6a): Rundenschaetzer-Differenz
            // `C_est * tanh((E(0) - E(1)) / B_est(Runde))`, reine
            // Zustandsfunktion, Nullsumme, geklammert -- DIESELBE Stelle im
            // Blatt-Pfad wie von par.3 verlangt, direkt hinter dem K3-Term.
            // Bei `C_est == 0` (Default) wird der Block KOMPLETT
            // uebersprungen: kein Solveraufruf, keine Rundung, bitidentisch
            // (gleiche Zusage wie bei `envelope_search_c == 0`). In Runde 5
            // ist der Term 0 (par.3: dort rechnet der exakte Loeser samt
            // Endwertung, dieselbe Auflage wie beim K3-Profil).
            let round_est_c = search_config.round_est_c;
            if round_est_c != 0.0 {
                let shift = round_estimate_shift_state(
                    &state,
                    round_est_c,
                    &search_config.round_est_b_profile,
                );
                today_value[0] = (today_value[0] + shift).clamp(0.0, 1.0);
                today_value[1] = (today_value[1] - shift).clamp(0.0, 1.0);
            }

            // K6 (PREREG_special_tile_yield.md par.13/par.13.1): Spezial-
            // Freischaltungs-Fortschritt `w * (U(0) - U(1)) / 18`, reine
            // Zustandsfunktion, Nullsumme, geklammert -- DIESELBE Stelle im
            // Blatt-Pfad wie K3 und K4, direkt hinter dem K4-Term. Bei
            // `w == 0` (Default) wird der Block KOMPLETT uebersprungen: keine
            // Fortschrittsrechnung, keine Rundung, bitidentisch (gleiche
            // Zusage wie bei `envelope_search_c == 0` und `round_est_c == 0`).
            // Kein Loeser und kein Netzaufruf -- `unlock_progress_beta` liest
            // nur das Brett.
            let special_unlock_w = search_config.special_unlock_w;
            if special_unlock_w != 0.0 {
                let shift = special_unlock_shift_state(
                    &state,
                    special_unlock_w,
                    search_config.special_unlock_beta,
                );
                today_value[0] = (today_value[0] + shift).clamp(0.0, 1.0);
                today_value[1] = (today_value[1] - shift).clamp(0.0, 1.0);
            }

            // Task #93: Wertungsplatten-Fortschritts-Additiv, NACH dem
            // Floor-Shaping-Additiv (koexistiert additiv, siehe
            // `apply_plate_shaping`-Kommentar). Bei `PLATE_SHAPING_ENABLED=false`
            // (Standard) exakte Identität -- der Block wird gar nicht ausgeführt.
            today_value = apply_plate_shaping(today_value, &state, parent_state);

            // Wertungsplatten-EGO-Shaping (Nutzer-Auftrag 2026-08-10, siehe
            // Modul-Kommentar bei `apply_scoring_shaping`) -- NACH dem
            // Task-#93-Plattenshaping (koexistieren additiv, unabhaengig
            // schaltbar). Bei `MOSAIC_WERTUNG_SHAPING_W` ungesetzt (Default
            // 0.0) exakte Identitaet -- der Fruehausstieg in
            // `apply_scoring_shaping_full` ueberspringt jede Rechnung.
            today_value = apply_scoring_shaping(today_value, &state);

            // Ownership-Verbraucher Teil 1 (`PREREG_ownership_consumer.md`
            // §2), NACH dem Heuristik-Pol -- gleiche Reihenfolge wie in
            // `net_leaf_eval`. Bei `MOSAIC_OWNERSHIP_W` ungesetzt (Default
            // 0,0) exakte Identitaet: `apply_ownership_shaping` steigt VOR
            // jeder Rechnung aus (kein Sigmoid, kein tanh, keine Rundung).
            today_value = apply_ownership_shaping(today_value, &state, &ownership);
            today_value
            };
            // Blattwert-Skala je Runde (par.7c der Wert-Kennzahl-Prereg): auf den
            // NETZ-Wert, VOR den Zustands-Korrekturen. Ohne Spec-Feld `None`:
            // `scale_leaf_value_for_round` gibt den Wert unveraendert zurueck.
            let round_scale = search_config.leaf_value_round_scale;
            let today_value =
                shape_leaf(scale_leaf_value_for_round(today_value, state.round_number, round_scale));
            let own_today_value = own_today_value
                .map(|v| shape_leaf(scale_leaf_value_for_round(v, state.round_number, round_scale)));

            // KEIN separates Freischalt-Shaping mehr (2026-08-11): der
            // Spezialfeld-Anteil (Kriterium 6 samt ungegatetem ⭐-Bonus) steckt
            // seit der Zusammenfuehrung IM `apply_scoring_shaping`-Term, mit
            // `alphas[6]` als Exponent und demselben Gewicht. Ein zweiter
            // Aufruf wuerde ihn doppelt zaehlen -- genau die Falle, die vorher
            // schon bei Kriterium 6 in beiden Funktionen bestand.

            // Rundenübergang (Phase wechselt von Drafting weg) per Chance-Node-
            // Sampling statt Einzelwert bewerten -- siehe round_transition.rs
            // fuer die Begruendung (verrauschtes Trainingsziel/Blattwert, da die
            // Fabrik-Neubefuellung sonst nirgends als echter Zufallsknoten
            // repraesentiert ist). Standardmaessig AUS (siehe Konstante unten) --
            // erst nach einer Val-R²-Verbesserung im Trainingsziel-Pfad
            // (self_play.rs::play_net_self_play_game) aktivieren.
            // Variante B (PREREG_round_transition_search_sampling.md par.9,
            // Knopf `MOSAIC_ROUND_TRANSITION_LEAF`): GLEICHER Wirkort wie der
            // Bestandsschalter darunter, aber anderer Inhalt -- Tiling beider
            // Seiten im Blatt, GENAU EINE Neubefuellung (par.10: echter Beutel
            // mit dem Turm daneben) mit stellungsgebundenem Seed (par.4.2), dann
            // EIN Netzaufruf auf dem Zustand NACH dem Uebergang. Bei Knopf 0
            // gibt `round_transition_leaf_value` in der ersten Zeile `None`
            // zurueck: kein Loeser, kein Netzaufruf, kein Zaehler, kein RNG --
            // der Bestandspfad bleibt bitidentisch.
            //
            // Reihenfolge: Variante B ZUERST. Beide Schalter zugleich waere ein
            // konfundierter Arm (par.4.3 zur Mehr-Faktoren-Disziplin); der
            // Bestandsschalter ist ohnehin eine Kompilierzeit-Konstante mit
            // Default `false`.
            //
            // Ersetzt einer der beiden Uebergangs-Zweige den Wert, gilt
            // er fuer BEIDE Akkumulatoren (dort wird nicht gemischt -- die
            // Bewerter rufen `net_leaf_eval_with` mit dem prozessweiten Blend;
            // Variante B ist im v35-Rezept aus, `ROUND_TRANSITION_SAMPLING` eine
            // Konstante `false`).
            if let Some(v) =
                round_transition_leaf_value(net_policy, net_value, &state, terminal, search_config)
            {
                // Rundenuebergangs-Blatt (Variante B, im Linien-Rezept aus): sein
                // Wert gilt auch als P(Sieg) (benannte Naeherung, enthaelt die
                // Korrekturen des Bewerters). Margin-Momente: kein Netz-Blatt
                // mit den Ausgaengen an diesem Knoten, also kein Beitrag.
                (v, v, v, None)
            } else if terminal && ROUND_TRANSITION_SAMPLING {
                let v = match crate::round_transition::resolve_to_pre_chance(&state) {
                    Some(pre) => crate::round_transition::sample_round_transition_value(
                        &pre,
                        crate::round_transition::N_SAMPLES_SEARCH,
                        // Dead Code bei `ROUND_TRANSITION_SAMPLING=false` (Standard) --
                        // faellt fuer eine spaetere Aktivierung konsistent auf den
                        // Value-Net (falls Hybrid) statt Policy-Net zurueck.
                        |s, _rng| {
                            net_leaf_eval_with(
                                net_value.unwrap_or(net_policy),
                                s,
                                search_config.single_pass_other_val,
                            )
                        },
                        rng,
                        std::time::Instant::now() + crate::round_transition::TIME_BUDGET,
                    ),
                    None => today_value, // defensiv, sollte durch das `terminal`-Gating nie vorkommen
                };
                // Stichproben-Mittel ueber Uebergaenge: keine Margin-Momente.
                (v, v, v, None)
            } else {
                // Bestand: kein zweiter Wert, der Zweitakkumulator sieht denselben.
                (today_value, own_today_value.unwrap_or(today_value), net_win_p, net_margin)
            }
        }
        LeafEval::Dfs => {
            let v = crate::profiling::timed(crate::profiling::note_dfs_eval_ns, || {
                crate::mcts::evaluate(&state, n_actions)
            });
            // DFS-Blatt: kein Netz, keine Margin-Momente.
            (v, v, v, None)
        }
    };
    Node {
        parent,
        children: Vec::new(),
        untried,
        action,
        player_who_acted,
        visits: 0,
        value: 0.0,
        prior,
        state,
        terminal,
        leaf_value,
        n_actions,
        // PREREG_denial_tiebreak.md: dieselben `points`/`opp_points`-Rohwerte,
        // die oben bereits fuer `blended_leaf_win_prob` berechnet wurden --
        // hier zusaetzlich abgelegt statt verworfen (kein Zusatz-Forward-Pass).
        points_forecast: points.first().copied(),
        opp_points_forecast: opp_points.first().copied(),
        // PREREG_points_head_plates.md (Stufe 2): `value` wurde oben bereits
        // für `blended_leaf_win_prob` gelesen (siehe `leaf_value`-Berechnung) --
        // hier zusätzlich abgelegt statt verworfen, exakt dasselbe Muster wie
        // `points_forecast`/`opp_points_forecast` (kein Zusatz-Forward-Pass).
        raw_value: value.first().copied(),
        other_raw_value,
        // PREREG_implicit_minimax_backup.md par.1: Blatt/Neuexpansion-Fall
        // ("v_IM = Netz-Value des Knotens") -- exakt derselbe Wert wie
        // `leaf_value`, spaeter per Backprop von `update_im_value_backup`
        // ueberschrieben, sobald es besuchte Kinder gibt.
        im_value: leaf_value,
        // `== leaf_value` (siehe oben).
        own_leaf_value,
        own_value_sum: 0.0,
        win_p_leaf,
        win_p_sum: 0.0,
        margin_leaf,
        margin_m1_sum: 0.0,
        margin_m2_sum: 0.0,
        margin_n: 0,
        halving_min_visits: 0,
        dice: DiceNodeKind::Decision,
        dice_members,
    }
}
