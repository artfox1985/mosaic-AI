//! Mondreihenfolge: Plackett-Luce, Auswahl und Nachsuche (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

// ── Suche-getriebene Moon-Order-Wahl ─────────────────────────────────────────
//
// Die Aktions-ID (`action_to_id`) kodiert `moon_order` NICHT – Farbe/Reihe/
// Fabrik bestimmen die ID, alle Reihenfolge-Varianten eines SmallFactorySun-
// Zugs fallen also auf dieselbe ID. Statt NUM_ACTIONS aufzublähen (würde alle
// bestehenden Checkpoints invalidieren), bleibt der 482-dim Policy-Head auf
// Farbe+Reihe beschränkt; die Permutations-Priors kommen SEPARAT aus dem
// moon_order_head (Plackett-Luce über die rohen 5 Farb-Scores) und werden erst
// beim Expandieren eines SmallFactorySun-Knotens mit dem Basis-Prior
// multipliziert: P(Zug) = P(Basis) × P(Order | Plackett-Luce).

/// TileColor → Index in COLOR_MAP-Reihenfolge (blau=0…türkis=4), sonst None.
fn color_idx5(c: TileColor) -> Option<usize> {
    TileColor::NORMAL.iter().position(|&x| x == c)
}

/// Alle EINDEUTIGEN Permutationen einer Farb-Multimenge (Tiles derselben Farbe
/// sind ununterscheidbar – Duplikate durch wiederholte Farben werden dedupliziert).
pub(super) fn unique_moon_orders(remaining: &[TileColor]) -> Vec<Vec<TileColor>> {
    fn permute(items: &mut Vec<TileColor>, k: usize, out: &mut Vec<Vec<TileColor>>) {
        if k == items.len() {
            out.push(items.clone());
            return;
        }
        for i in k..items.len() {
            items.swap(k, i);
            permute(items, k + 1, out);
            items.swap(k, i);
        }
    }
    if remaining.is_empty() {
        return vec![Vec::new()];
    }
    let mut items = remaining.to_vec();
    let mut out = Vec::new();
    permute(&mut items, 0, &mut out);
    out.sort_by(|a, b| {
        let av: Vec<&str> = a.iter().map(|c| c.value()).collect();
        let bv: Vec<&str> = b.iter().map(|c| c.value()).collect();
        av.cmp(&bv)
    });
    out.dedup();
    out
}

/// Plackett-Luce-Wahrscheinlichkeit einer konkreten Farbfolge unter den 5 rohen
/// Moon-Head-Scores (unnormalisiert, Reihenfolge wie `TileColor::NORMAL`):
/// sequenzieller Softmax über die jeweils noch verbleibenden Farben.
pub(super) fn plackett_luce_prob(scores: &[f32; 5], seq: &[TileColor]) -> f64 {
    let mut counts = [0i32; 5];
    for &c in seq {
        if let Some(i) = color_idx5(c) {
            counts[i] += 1;
        }
    }
    let mut p = 1.0f64;
    for &c in seq {
        let Some(cid) = color_idx5(c) else { continue };
        let avail: Vec<usize> = (0..5).filter(|&i| counts[i] > 0).collect();
        if avail.len() > 1 {
            let max_s = avail.iter().map(|&i| scores[i]).fold(f32::NEG_INFINITY, f32::max);
            let exps: Vec<f64> = avail.iter().map(|&i| ((scores[i] - max_s) as f64).exp()).collect();
            let sum: f64 = exps.iter().sum::<f64>().max(1e-12);
            let pos = avail.iter().position(|&i| i == cid).unwrap();
            p *= exps[pos] / sum;
        } // avail.len() <= 1: einziger Rest-Kandidat -> P=1, kein Beitrag
        counts[cid] -= 1;
    }
    p
}

// ── Mondstapel-Nachsuche (PREREG_moon_stack_order.md par.9, Stufe 3) ──────

/// Unterscheidungswert des Zufallsstroms der Mondstapel-Nachsuche
/// (`PREREG_search_rng_split.md`-Muster, gleiche Bauform wie
/// `self_play::EXCURSION_SEED_DISTINGUISHER` und
/// `self_play::RETURN_ORDER_SEED_DISTINGUISHER`).
///
/// EIGENER Wert, weder der eine noch der andere: alle drei ziehen mit
/// demselben Zaehler-Argument aus `derive_search_seed`, ein geteilter
/// Unterscheidungswert wuerde also identische Stroeme ergeben.
///
/// Er steht hier und nicht in `self_play.rs`, weil die Nachsuche ein
/// SUCH-Schritt ist (sie laeuft in jeder Netz-Arena, im Referee und in der
/// GUI, nicht nur im aufzeichnenden Self-Play).
pub(crate) const MOON_ORDER_SEARCH_SEED_DISTINGUISHER: u64 = 0x3D00_57AC_5EED_C0DE;

/// Die 5 rohen Moon-Order-Scores des Netzes fuer `state` -- derselbe
/// Extraktionsweg wie in [`drafting_action_priors`] und
/// [`node_from_net_outputs`] (Kopf `moon`, Reihenfolge `TileColor::NORMAL`).
/// Ein Forward-Pass; fehlt der Kopf, bleiben alle Scores `0.0` und
/// Plackett-Luce liefert eine Gleichverteilung ueber die Varianten.
pub(super) fn net_moon_scores(net: &Net, state: &GameState) -> [f32; 5] {
    let feats = crate::profiling::timed(crate::profiling::note_features_ns, || {
        crate::features::features_for_net(net, state)
    });
    let (_logits, _value, moon, _points) = match try_batched_single_eval(net, &feats) {
        Some(row) => row,
        None => crate::profiling::timed_net_eval(1, || {
            net.eval(&feats).unwrap_or_else(|_| {
                note_net_eval_failure();
                (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new())
            })
        }),
    };
    let mut moon_scores = [0f32; 5];
    for (i, s) in moon.iter().take(5).enumerate() {
        moon_scores[i] = *s;
    }
    moon_scores
}

/// Reiner Kern der Nachsuche -- KEIN `Net`-Zugriff, keine Zufallszahl, direkt
/// testbar (gleiches Trennungsmuster wie `calibrate_win_prob_with` /
/// `apply_denial_tiebreak_with`).
///
/// Ablauf (`PREREG_moon_stack_order.md` par.9):
///   1. Kandidaten sind die EINDEUTIGEN Permutationen der Reststeine
///      ([`unique_moon_orders`], unveraendert -- hoechstens 3! = 6).
///   2. Der vorhandene `moon`-Kopf ordnet sie vor (Plackett-Luce wie im
///      Fan-out). Die Reihenfolge ist damit ABSTEIGEND nach Prior; sie
///      entscheidet, in welcher Reihenfolge bewertet wird, und sie
///      entscheidet bei Wertgleichheit (striktes `<` unten behaelt den
///      hoeheren Prior).
///   3. `evaluate(folgezustand, rang)` liefert den Wert des Folgezustands
///      AUS SICHT DES SPIELERS, DER DORT AM ZUG IST -- das ist der GEGNER.
///      Gewaehlt wird deshalb das MINIMUM. `None` heisst "nicht bewertbar"
///      (der Kandidat faellt aus, ohne die anderen zu beeinflussen).
///
/// Rueckgabe `None`: es gibt nichts zu entscheiden (weniger als zwei
/// eindeutige Reihenfolgen) oder kein Kandidat war bewertbar -- der Aufrufer
/// behaelt dann die kanonische Reihenfolge, die schon in `m` steht.
pub(super) fn choose_moon_order_with<F>(
    state: &GameState,
    m: &Move,
    moon_scores: &[f32; 5],
    mut evaluate: F,
) -> Option<Vec<TileColor>>
where
    F: FnMut(&GameState, usize) -> Option<f64>,
{
    if m.take.source != TakeSource::SmallFactorySun || m.take.moon_order.len() < 2 {
        return None;
    }
    let variants = unique_moon_orders(&m.take.moon_order);
    if variants.len() < 2 {
        // Alle Reststeine derselben Farbe: eine einzige Reihenfolge, kein
        // Entscheid (par.3: der Ausnahmefall).
        return None;
    }
    // Vorordnung durch den Kopf. `sort_by` ist STABIL, und
    // `unique_moon_orders` liefert bereits eine feste Reihenfolge -- bei
    // gleichem Prior bleibt die Ordnung damit deterministisch.
    let mut ranked: Vec<(Vec<TileColor>, f64)> = variants
        .into_iter()
        .map(|seq| {
            let p = plackett_luce_prob(moon_scores, &seq);
            (seq, p)
        })
        .collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let mut best: Option<(usize, f64)> = None;
    for (rank, (seq, _prior)) in ranked.iter().enumerate() {
        let mut candidate = m.clone();
        candidate.take.moon_order = seq.clone();
        crate::profiling::note_gamestate_clone();
        let mut g = Game { state: state.clone() };
        if g.apply_drafting(&Action::Stone(candidate)).is_err() {
            continue;
        }
        // Der Zug ist ausgefuehrt und `switch_player()` gelaufen
        // (`game.rs::apply_drafting`, Zweig `Action::Stone`) -- im
        // Folgezustand ist der GEGNER am Zug, genau der Halbzug, in dem sich
        // die Reihenfolge auswirkt (nur der OBERSTE Stein eines Mondstapels
        // ist ziehbar, `factory.rs:76`/`:96-97` `stack.last()`).
        let mut next = g.state;
        next.log.clear();
        if next.phase != Phase::Drafting {
            // Defensiv: nach einem Sonnenzug mit Rest >= 2 liegt der Rest auf
            // dem Mond, die Fabrik ist also nicht leer und die Runde nicht zu
            // Ende. Sollte es doch je so kommen, faellt der Kandidat aus,
            // statt eine Nicht-Drafting-Stellung in die Suche zu geben.
            continue;
        }
        let Some(opp_value) = evaluate(&next, rank) else { continue };
        if best.is_none_or(|(_, b)| opp_value < b) {
            best = Some((rank, opp_value));
        }
    }
    best.map(|(rank, _)| ranked[rank].0.clone())
}

/// Das TOR der Nachsuche als eigene, reine Funktion -- ohne `Net`, ohne
/// `rng`, direkt testbar (`PREREG_moon_stack_order.md` par.9, harte Auflage
/// "Bitidentitaet bei 0 und 1").
///
/// `true` genau dann, wenn ALLE vier Bedingungen gelten:
///   1. `moon_order_variants == `[`MOON_ORDER_VARIANTS_POST_SEARCH`],
///   2. `moon_order_search_sims > 0`,
///   3. die gewaehlte Aktion ist ein `SmallFactorySun`-Zug mit mindestens
///      zwei Reststeinen (dieselbe Bedingung wie der Fan-out in
///      [`build_untried_actions`]),
///   4. es gibt mindestens ZWEI eindeutige Reihenfolgen (bei drei gleichen
///      Resten gibt es nichts zu entscheiden, par.3).
///
/// Ist das Tor zu, ruehrt [`moon_order_post_search`] weder das Netz noch den
/// Zufallsstrom an.
pub(crate) fn moon_order_post_search_applies(
    search_config: &SearchConfig,
    action: Option<&Action>,
) -> bool {
    if search_config.moon_order_variants != MOON_ORDER_VARIANTS_POST_SEARCH
        || search_config.moon_order_search_sims == 0
    {
        return false;
    }
    let Some(Action::Stone(m)) = action else { return false };
    m.take.source == TakeSource::SmallFactorySun
        && m.take.moon_order.len() >= 2
        && unique_moon_orders(&m.take.moon_order).len() >= 2
}

// DIAGNOSE-ZAEHLER der Mondstapel-Nachsuche (PREREG_moon_stack_order.md par.9g,
// nachgetragen 2026-09-15). Zaehlt je Thread, wie oft die Nachsuche gelaufen ist
// und wie oft sie dabei eine ANDERE als die kanonische Reihenfolge gewaehlt hat.
//
// Warum ueberhaupt: ohne diese beiden Zahlen ist aus den Logs eines A/B nicht
// ablesbar, ob die Nachsuche ins Leere greift. Ein Nullbefund heisst dann
// entweder "sie waehlt fast immer dasselbe wie der Bestand" (dann ist der
// Horizont nicht der Hebel und Weg C aus par.10 faellt) oder "sie waehlt oft
// anders und es aendert den Ausgang nicht" (dann bleibt Weg C). Der Streu-Knopf
// der Rueckgabe hat seine `[return_order]`-Zeile seit dem Bau
// (self_play.rs:1188/1207); bei Stufe 3 wurde sie vergessen.
//
// Warum THREAD-LOKAL und nicht als Logzeile an Ort und Stelle: `state` ist hier
// nur unveraenderlich geliehen, `log_event` braucht `&mut`. Ein `println!` wuerde
// auf stdout landen statt im Spiel-Log und bei rund 24 Ereignissen je Partie die
// Laufausgabe fluten. Der Self-Play-Pfad liest die Zaehler am Partieende einmal
// aus (`take_moon_order_diag`) und schreibt EINE Zeile.
//
// Kosten bei ausgeschalteter Nachsuche: keine. Der Zaehler wird erst hinter dem
// Early-Out von `moon_order_post_search_applies` beruehrt, der Zweig bleibt bei
// `moon_order_variants != 2` unbetreten und damit bitidentisch.
thread_local! {
    pub(super) static MOON_ORDER_DIAG: std::cell::Cell<(u64, u64)> = const { std::cell::Cell::new((0, 0)) };
}

/// Liest die Zaehler aus und setzt sie zurueck: `(applied, changed)`.
/// Zuruecksetzen gehoert dazu, damit die Zahl einer Partie gehoert und nicht dem
/// Thread seit Prozessstart -- der Worker spielt viele Partien hintereinander.
pub fn take_moon_order_diag() -> (u64, u64) {
    MOON_ORDER_DIAG.with(|c| c.replace((0, 0)))
}

/// Nachsuche ueber die Mondstapel-Reihenfolge, NACH der Zugwahl
/// (`PREREG_moon_stack_order.md` par.9, Stufe 3).
///
/// **Sie laeuft ausschliesslich bei `search_config.moon_order_variants ==`
/// [`MOON_ORDER_VARIANTS_POST_SEARCH`].** Bei `0` und `1` ist die erste Zeile
/// ein Early-Out: kein Netzaufruf, keine Zustandskopie, KEINE Zufallszahl aus
/// `rng` -- der Ablauf bleibt bitidentisch zum Bestand. Das gilt auch fuer
/// jeden Zug, der gar kein Sonnenzug aus einer kleinen Fabrik mit mindestens
/// zwei Reststeinen ist (zweiter Early-Out, vor der Seed-Ziehung).
///
/// Bewertet wird JE VARIANTE ein FOLGEZUSTAND, in dem der GEGNER am Zug ist,
/// mit [`build_net_tree`] -- der vorhandene Suchtreiber, kein zweiter.
/// Kennzahl ist [`v_mix`] an dessen Wurzel: der Wert aus Sicht des Spielers,
/// der dort am Zug ist (`node_own_value`-Doku), gemischt mit den Q-Werten der
/// bereits besuchten Kinder. Genau dieses Mischen ist der Zweck -- eine reine
/// Blattbewertung saehe nicht, was der Gegner mit dem obersten Stein macht
/// (par.9: "Eine reine Blattbewertung reicht dafuer NICHT").
///
/// **Determinismus:** aus `rng` wird GENAU EINE Zahl gezogen, und zwar nur,
/// wenn die Nachsuche wirklich laeuft. Aus ihr leitet
/// `derive_search_seed(base ^ `[`MOON_ORDER_SEARCH_SEED_DISTINGUISHER`]`,
/// rang)` je Variante einen eigenen Strom ab (Muster
/// `PREREG_search_rng_split.md`). Damit haengt der Zufall der Nachsuche nicht
/// davon ab, wie viele Zahlen sie selbst verbraucht, und der Hauptstrom
/// verschiebt sich um genau einen Zug. Kein globaler RNG.
#[allow(clippy::too_many_arguments)]
pub(crate) fn moon_order_post_search<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    action: Option<Action>,
    c_puct: f64,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Option<Action> {
    if !moon_order_post_search_applies(search_config, action.as_ref()) {
        return action;
    }
    // Weg A hat Vorrang vor Stufe 3: spielt diese Seite mit dem
    // Entscheidungsknoten, ist die Reihenfolge in `action` ohnehin nur ein
    // Platzhalter (`apply_drafting` verwirft sie und oeffnet den Knoten) -- eine
    // Nachsuche darueber waere verworfenes Rechnen. Bei ausgeschaltetem Tor
    // (Bestand, `moon_order_variants == 2`) ist die Bedingung `false` und der
    // Zweig unveraendert.
    if let Some(Action::Stone(m)) = action.as_ref() {
        if crate::game::moon_order_node_applies(state, m) {
            return action;
        }
    }
    // par.11 Weg C3: bei `moon_order_search_scale == 1` wird das Budget mit der
    // Rundenrestlaenge gewichtet (Faktor 0,5 bis 1,5, im Mittel rund 1) --
    // frueh in der Runde laenger rechnen, kurz vor Schluss kuerzer. Bei 0 ist
    // es exakt der Bestandswert, kein Aufruf, bitidentisch.
    let sims = if search_config.moon_order_search_scale == 1 {
        ((search_config.moon_order_search_sims as f64 * moon_order_scale_factor(state)).round())
            .max(1.0) as u32
    } else {
        search_config.moon_order_search_sims
    };
    let m = match action.as_ref() {
        Some(Action::Stone(m)) => m.clone(),
        // Vom Tor bereits ausgeschlossen -- der Zweig ist unerreichbar und
        // steht nur, weil das Muster hier gebunden werden muss.
        _ => return action,
    };
    // Ab hier laeuft die Nachsuche wirklich -- erst JETZT kostet sie einen
    // Netzaufruf und genau eine Zahl aus dem Suchstrom.
    let moon_scores = net_moon_scores(net_policy, state);
    let base: u64 = rng.random();
    // Review-Befund #8 (`PREREG_moon_stack_order.md` par.13): `next` hat den
    // GEGNER am Zug, gesucht wird aber fuer den Spieler, der den Mondzug macht.
    // Bis 2026-09-26 determinisierte `build_net_tree` mit `viewer =
    // next.current_player` -- die Nachsuche kannte die Rueckgabe-Bloecke des
    // Gegners in echter Reihenfolge (Orakel) und mischte den eigenen. Jetzt
    // ist der Betrachter ausdruecklich der Ziehende, wie bei
    // `search_start_placement`. Der Pfad laeuft nur bei `moon_order_variants
    // == 2`; der Bestand (1) erreicht diese Zeile nie.
    let mover = state.current_player;
    let chosen = choose_moon_order_with(state, &m, &moon_scores, |next, rank| {
        use rand::SeedableRng as _;
        let mut sub = rand::rngs::StdRng::seed_from_u64(derive_search_seed(
            base ^ MOON_ORDER_SEARCH_SEED_DISTINGUISHER,
            rank as u64,
        ));
        let nodes = build_net_tree_for(
            net_policy, net_value, next, sims, c_puct, false, &mut sub, None, None, search_config, Some(mover),
        );
        Some(v_mix(&nodes, 0))
    });
    match chosen {
        Some(seq) => {
            // par.9g: Ausloesung und Abweichung zaehlen, bevor `seq` einzieht.
            // `m.take.moon_order` ist hier noch die KANONISCHE Reihenfolge --
            // die Nachsuche faechert nicht auf, sie entscheidet nachtraeglich.
            let changed = u64::from(m.take.moon_order != seq);
            MOON_ORDER_DIAG.with(|c| {
                let (a, ch) = c.get();
                c.set((a + 1, ch + changed));
            });
            let mut mm = m;
            mm.take.moon_order = seq;
            Some(Action::Stone(mm))
        }
        None => action,
    }
}
