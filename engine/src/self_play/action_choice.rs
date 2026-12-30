//! Aktionswahl aus Besuchszahlen: Temperaturen, Gewichte, Argmax-Varianten (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Gewichtete Policy aus der Wurzelkind-Statistik:
/// `visits^(1/temp) * max(q,1e-6)^2`, normalisiert. Liefert die gewählte Aktion
/// (per Gewichten gesampelt), die Policy-Einträge (agent_env-Schema) und ob
/// der Zufalls-Rueckfall gegriffen hat (#16, dritter Wert; einziger Aufrufer
/// ist `HeuristicSelfPlayAgent::decide`).
pub(super) fn drafting_policy<R: Rng + ?Sized>(
    state: &GameState,
    actions: &[Action],
    base_sims: u32,
    c: f64,
    play_temp: f64,
    rng: &mut R,
    variant: crate::mcts::HeuristicVariant,
) -> (Action, Vec<Value>, bool) {
    let sims = dynamic_sims(base_sims, actions.len());
    // `Hv1` laeuft ueber dieselbe Suche wie zuvor -- der Anker bleibt
    // unberuehrt.
    let stats = root_child_stats_with_variant(state, sims, c, rng, variant); // Vec<(Action, visits, q)>

    if stats.is_empty() {
        // #16: Rueckfall -- das Policy-Ziel ist eine Eins auf einem
        // ZUFAELLIGEN Zug, kein Suchergebnis. Gemeldet ueber den dritten Wert.
        let a = actions.choose(rng).cloned().unwrap_or(Action::Pass);
        let entry = json!({ "action": action_to_env_dict(state, &a), "prob": 1.0 });
        return (a, vec![entry], true);
    }

    // Gewichte für eine Temperatur: visits^(1/temp)·q², mit reinem-Visits-Fallback.
    let weights_for = |t: f64| -> (Vec<f64>, f64) {
        let inv = 1.0 / t.max(1e-6);
        let mut w: Vec<f64> = stats
            .iter()
            .map(|(_, v, q)| (*v as f64).powf(inv) * q.max(1e-6).powi(2))
            .collect();
        let mut s: f64 = w.iter().sum();
        if !(s > 0.0) {
            w = stats.iter().map(|(_, v, _)| (*v as f64).powf(inv)).collect();
            s = w.iter().sum();
        }
        (w, s)
    };

    // TARGET (aufgezeichnet): scharf via TARGET_TEMP → Destillation der besten
    // Heuristik-Züge, damit das Netz eine lernbar-scharfe Policy bekommt.
    let (tw, ts) = weights_for(TARGET_TEMP);
    let policy: Vec<Value> = if ts > 0.0 {
        stats
            .iter()
            .zip(tw.iter())
            .map(|((a, _, _), w)| json!({ "action": action_to_env_dict(state, a), "prob": w / ts }))
            .collect()
    } else {
        vec![json!({ "action": action_to_env_dict(state, &stats[0].0), "prob": 1.0 })]
    };

    // PLAY: moderate Temperatur → gespielte Aktion sampeln (Zustandsvielfalt).
    let (pw, ps) = weights_for(play_temp);
    let idx = if ps > 0.0 { weighted_index(&pw, ps, rng) } else { 0 };
    (stats[idx].0.clone(), policy, false)
}

/// Sampelt einen Index proportional zu `weights` (Summe = `total`).
pub(super) fn weighted_index<R: Rng + ?Sized>(weights: &[f64], total: f64, rng: &mut R) -> usize {
    let mut r = rng.random_range(0.0..total.max(f64::MIN_POSITIVE));
    for (i, w) in weights.iter().enumerate() {
        r -= w;
        if r <= 0.0 {
            return i;
        }
    }
    weights.len().saturating_sub(1)
}

/// Deterministisches Gegenstueck zu [`weighted_index`] (τ-Annealing,
/// `evaluations/PREREG_search_path_remeasurements.md` Messung 3): liefert den
/// Index des GROESSTEN Eintrags in `weights` -- bei Gleichstand den ERSTEN
/// (stabil, reproduzierbar, kein RNG-Verbrauch). Reine Funktion ohne Netz-/
/// Env-/RNG-Zugriff, direkt ohne Suchbaum testbar. Leeres `weights` gibt `0`
/// zurueck (der einzige Aufrufer `net_drafting_policy` garantiert an dieser
/// Stelle bereits nicht-leere `stats`/`weights` -- der leere Fall ist dort
/// VOR der idx-Berechnung per Fruehausstieg abgefangen).
pub(super) fn argmax_index(weights: &[f64]) -> usize {
    let mut best_i = 0usize;
    let mut best_v = f64::NEG_INFINITY;
    for (i, &w) in weights.iter().enumerate() {
        if w > best_v {
            best_v = w;
            best_i = i;
        }
    }
    best_i
}

/// Zugwahl "Besuche, dann Q": `max_by` ueber `(visits, Q)` (Fund 2, B2,
/// Vollaudit 2026-07-21, gleiches Muster wie `net_mcts::best_root_child`). Bei
/// vollem Gleichstand (gleiche Besuche UND gleiches Q) gewinnt der LETZTE
/// Eintrag (Eigenschaft von `Iterator::max_by`). Einzige Quelle fuer den
/// `deterministic`-Zweig und fuer Modus 1 des tau-Stichentscheids
/// (`PREREG_asymmetric_selfplay.md` par.5e1), damit beide nicht auseinanderlaufen.
/// Leeres `stats` -> `0`.
pub(super) fn visits_then_q_index(stats: &[(Action, u32, f64)]) -> usize {
    stats
        .iter()
        .enumerate()
        .max_by(|(_, (_, v1, q1)), (_, (_, v2, q2))| {
            v1.cmp(v2).then(q1.partial_cmp(q2).unwrap_or(std::cmp::Ordering::Equal))
        })
        .map(|(i, _)| i)
        .unwrap_or(0)
}

/// Modus 2 des tau-Stichentscheids (par.5e1): unter den Halving-Ueberlebenden
/// (`own.children` mit `visits > 0 && visits >= own.n_min`) das Kind mit dem hoechsten Q (`Q_own`, ohne
/// Seiten-Blend gleich dem Such-Q); Gleichstand: mehr Besuche, dann der
/// fruehere Eintrag. Rueckgabe = Index in `stats` (Suche ueber die Aktion).
/// `None` ohne Wurzelstatistik (Runde-5-Loeser, Mehrwelten-Wald), ohne
/// Ueberlebende oder wenn die Aktion nicht in `stats` steht.
pub(super) fn survivor_best_q_index(
    stats: &[(Action, u32, f64)],
    own: Option<&crate::net_mcts::RootOwnStats>,
) -> Option<usize> {
    let own = own?;
    let best = own
        .children
        .iter()
        .filter(|(_, v, _)| *v > 0 && *v >= own.n_min)
        .reduce(|b, c| if c.2 > b.2 || (c.2 == b.2 && c.1 > b.1) { c } else { b })?;
    stats.iter().position(|(a, _, _)| *a == best.0)
}

/// Index der GESPIELTEN Aktion im tau-Zweig fuer Modus 2 und 3 von
/// `SearchConfig::tau_tiebreak_q` (par.5e1). Modus 0 ruft diese Funktion NICHT
/// (Bestand bleibt `argmax_index`). Beide fallen ohne Ueberlebende auf
/// `visits_then_q_index` zurueck. Kein RNG, kein Netz.
pub(super) fn tau_tiebreak_index(
    stats: &[(Action, u32, f64)],
    own: Option<&crate::net_mcts::RootOwnStats>,
    mode: u8,
) -> usize {
    if mode == crate::net_mcts::TAU_TIEBREAK_Q_SURVIVORS {
        if let Some(i) = survivor_best_q_index(stats, own) {
            return i;
        }
    }
    if mode == crate::net_mcts::TAU_TIEBREAK_Q_GUMBEL {
        let best = own.and_then(|o| o.gumbel_best.as_ref());
        if let Some(i) = best.and_then(|a| stats.iter().position(|(b, _, _)| b == a)) {
            return i;
        }
    }
    visits_then_q_index(stats)
}

/// Aktionsabhaengige Temperatur `T(n)` der Zugwahl: je weniger legale
/// Aktionen zur Wahl stehen, desto schaerfer wird gesampelt. Port von
/// `self_play.py:172`; `n` ist die Zahl der LEGALEN AKTIONEN
/// (`actions.len()`), nicht die Zahl der Wurzelkinder der Suche.
///
/// EINZIGE Quelle der Staffel fuer beide Pfade: den Heuristik-Pfad
/// (`HeuristicSelfPlayAgent::decide` -> `drafting_policy`s `play_temp`) und,
/// hinter dem Knopf `MOSAIC_ACTION_TEMP`, den Netz-Pfad
/// (`net_drafting_policy`, `evaluations/PREREG_v25_window.md` par.14, Arme
/// S2/S5). Vorher stand die Staffel als Literal-Kette im Heuristik-Agenten;
/// zentralisiert, damit "genau dieselbe Staffel" eine Eigenschaft des Codes
/// ist und nicht eine Zusage in einem Kommentar. Werte unveraendert.
pub(super) fn action_temp_for(n: usize) -> f64 {
    if n > 50 {
        0.7
    } else if n > 15 {
        0.4
    } else {
        0.15
    }
}

/// Untere und obere Temperatur der GLATTEN Form sowie ihre Anker auf der
/// Aktionszahl (`MOSAIC_ACTION_TEMP=2`, `evaluations/PREREG_v25_window.md`
/// par.14d). Die Anker sind GEMESSEN, nicht gewaehlt: aus 8.025
/// DRAFTING-Entscheiden (`phase == "drafting"`, sieben b06-Chargen) ist der
/// Median 10 und die Dezilfolge 2/3/4/6/10/16/25/43/72. `2` ist das erste,
/// `72` das neunte Dezil.
///
/// **BERICHTIGUNG 2026-09-07:** hier standen zuerst Median 4 und die Dezile
/// 1/1/2/3/4/8/15/30/64. Diese Zahlen stammen aus einer Messung ueber ALLE
/// Records, also Drafting UND Tiling -- und der Knopf wirkt ausschliesslich im
/// Drafting (`net_drafting_policy`). Die Tiling-Entscheide mit ihren wenigen
/// Aktionen haben den Median halbiert. Nachgemessen: mit Tiling 4, ohne 10.
const ACTION_TEMP_SMOOTH_LO: f64 = 0.2;
const ACTION_TEMP_SMOOTH_HI: f64 = 0.8;
const ACTION_TEMP_SMOOTH_N_LO: f64 = 2.0;
const ACTION_TEMP_SMOOTH_N_HI: f64 = 72.0;

/// Glatte aktionsabhaengige Temperatur (`MOSAIC_ACTION_TEMP=2`): logarithmisch
/// von [`ACTION_TEMP_SMOOTH_LO`] bei [`ACTION_TEMP_SMOOTH_N_LO`] Aktionen bis
/// [`ACTION_TEMP_SMOOTH_HI`] bei [`ACTION_TEMP_SMOOTH_N_HI`], ausserhalb
/// gekappt. Nutzer-Vorgabe 2026-09-07 (par.14d).
///
/// LOGARITHMISCH und nicht linear, weil die gemessene Verteilung stark schief
/// ist: 70 % der Entscheide haben hoechstens 15 Aktionen. Linear laege fast
/// alles am unteren Ende und die Kurve waere praktisch eine Stufe.
///
/// Die Kopplung an die Aktionszahl hat einen inhaltlichen Grund, nicht nur
/// einen statistischen (Nutzer 2026-09-07): eine hohe Aktionszahl entsteht
/// nur, solange Kuppelplatten gelegt und rotiert werden koennen. Sie zeigt
/// also an, dass die Plattenwahl noch offen ist -- und genau dort ist die
/// Entscheidung folgenreich und Exploration wertvoll.
///
/// `n = 0` kann in der Zugwahl nicht vorkommen (ohne legale Aktion gibt es
/// keine Entscheidung); `max(1)` haelt die Funktion trotzdem total, statt sich
/// auf den Aufrufer zu verlassen. Reine Funktion, direkt unit-testbar.
pub(super) fn action_temp_smooth(n: usize) -> f64 {
    let n = n.max(1) as f64;
    let span = ACTION_TEMP_SMOOTH_N_HI.ln() - ACTION_TEMP_SMOOTH_N_LO.ln();
    let t = (n.ln() - ACTION_TEMP_SMOOTH_N_LO.ln()) / span;
    (ACTION_TEMP_SMOOTH_LO + (ACTION_TEMP_SMOOTH_HI - ACTION_TEMP_SMOOTH_LO) * t)
        .clamp(ACTION_TEMP_SMOOTH_LO, ACTION_TEMP_SMOOTH_HI)
}

/// Zugwahl-Gewichte des NETZ-Pfads unter aktionsabhaengiger Temperatur
/// (`evaluations/PREREG_v25_window.md` par.14, Arme S2/S5): `visits^(1/T(n))`
/// statt der rohen Besuchszahlen, zusammen mit deren Summe -- [`weighted_index`]
/// verlangt als `total` die Summe GENAU der Gewichte, aus denen gezogen wird.
///
/// `mode` ist der Knopfwert `MOSAIC_ACTION_TEMP`: `1` = Staffel des
/// Heuristik-Pfads ([`action_temp_for`]), `2` = glatte Form
/// ([`action_temp_smooth`], par.14d).
///
/// `mode = 0` (Default des Knopfs `MOSAIC_ACTION_TEMP`) gibt sofort
/// `None` zurueck: der Aufrufer sampelt dann unveraendert aus den rohen
/// Besuchszahlen, ohne eine einzige zusaetzliche Fliesskomma-Operation und
/// ohne zusaetzliche Zufallszahl. Das ist die Bitidentitaet bei AUS.
///
/// `None` auch, wenn die transformierte Summe unbrauchbar wird (nicht endlich
/// oder nicht > 0) -- dann faellt die Zugwahl auf die rohen Besuche zurueck,
/// gleiche Schutzrichtung wie `drafting_policy`s Visits-Fallback in
/// `weights_for`. Ein Ueberlauf ist bei realistischen Besuchszahlen nicht zu
/// erwarten (`1/T <= 6,67` bei der Staffel, `<= 5,0` bei der glatten Form; es
/// braeuchte `visits > 1e46`): Vorsicht, kein
/// beobachteter Fall.
///
/// Reine Funktion -- der Knopfzustand kommt als Parameter, kein Env-Zugriff,
/// kein Netz, kein Suchbaum; deshalb direkt unit-testbar.
pub(super) fn action_temp_weights(visits: &[f64], n_actions: usize, mode: u8) -> Option<(Vec<f64>, f64)> {
    let temp = match mode {
        1 => action_temp_for(n_actions),
        2 => action_temp_smooth(n_actions),
        _ => return None,
    };
    let inv = 1.0 / temp;
    let w: Vec<f64> = visits.iter().map(|v| v.powf(inv)).collect();
    let s: f64 = w.iter().sum();
    (s.is_finite() && s > 0.0).then_some((w, s))
}

// ── Stapel-Zieh-Aufloesung (Aktion A: weiterziehen oder aufhoeren?) ─────────
//
// Regelwerk (Nutzer-Fund): beim Ziehen zeigt die RUECKSEITE nur den TYP der
// Platte (Special vs. Wild, siehe DomeTile::is_special_type) -- die
// Vorderseite (Farbanordnung) sieht man erst, wenn man beschliesst
// aufzuhoeren. Das ist ein echter sequenzieller Stopp-Prozess: Platte
// ziehen (−1 Pkt), Typ pruefen, weiterziehen-oder-aufhoeren entscheiden,
// wiederholen. Erst beim Aufhoeren werden alle gezogenen Platten
// aufgedeckt und eine gewaehlt.
//
// Deshalb ist `Action::DrawStackPeek` jetzt eine ECHTE Engine-Aktion (siehe
// game.rs) statt eines vorab berechneten `num_drawn` -- diese Funktion
// fuehrt den kompletten Vorgang aus (mehrere echte apply_drafting-Aufrufe),
// per Ein-Schritt-Erwartungswert-Vergleich: "aufhoeren" nutzt die exakte
// Bewertung der bereits gezogenen (Front bekannt), "weiterziehen" nur den
// TYP-Durchschnitt ueber den echten Rest-Stapel (Menge bekannt via
// dome_pool_mask-Feature, Reihenfolge nicht -- kein Vorgriff auf konkrete
// Farben ungezogener Karten, sonst waere das kein fairer Spielzug mehr).
// Kein Rollout/Resampling noetig: die Restbestands-TYP-Verteilung ist exakt
// bekannt, nur die Reihenfolge nicht -- der Durchschnitt ueber den echten
// Rest-Pool IST bereits der korrekte Erwartungswert.
//
// Fuer die Heuristik-MCTS (Stufe 1) wird das bewusst NICHT nachgebaut (siehe
// mcts.rs::move_priority) -- nur der Netz-Pfad nutzt diese Funktion.
