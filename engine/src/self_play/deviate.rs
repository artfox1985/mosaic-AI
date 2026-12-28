//! Abweichungs-Knoten (deviate): Wahrscheinlichkeit, Ort und beste Abweichung (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Weg C unter Klasse W (par.3b Punkt 5): die Abweichung waehlt aus der
/// Kandidatenliste der Wurzel, und dort sind an einem Wuerfel-Knoten alle
/// Plattenaktionen EINE Kante. Liefert die zusammengefasste Liste (alle
/// Plattenaktionen durch die ERSTE ersetzt, an deren Stelle) und den
/// auszuschliessenden Suchzug in derselben Abbildung (war er eine Platte, faellt
/// damit "Platte legen" als Ganzes heraus, sonst kaeme die Abweichung auf
/// denselben Wuerfelzug hinaus). Ohne Plattenaktion: Liste und Suchzug
/// unveraendert.
pub(super) fn collapse_plate_actions_for_deviation(actions: &[Action], search_action: &Action) -> (Vec<Action>, Action) {
    let Some(rep) = actions.iter().find(|a| is_dome_plate_action(a)).cloned() else {
        return (actions.to_vec(), search_action.clone());
    };
    let mut out: Vec<Action> = Vec::with_capacity(actions.len());
    for a in actions {
        if !is_dome_plate_action(a) {
            out.push(a.clone());
        } else if *a == rep {
            out.push(rep.clone());
        }
    }
    let exclude = if is_dome_plate_action(search_action) { rep } else { search_action.clone() };
    (out, exclude)
}

/// Distinguisher fuer den Abweichungs-Strom. Der Seed der Abweichung darf
/// nicht bit-fuer-bit mit `derive_search_seed(game_seed, move_number)` der
/// SUCHE desselben Halbzugs zusammenfallen -- gleiches Muster und gleicher
/// Grund wie der `DISTINGUISHER` im (entfernten) `asym_preference_side`.
pub(super) const DEVIATE_SEED_DISTINGUISHER: u64 = 0x0DE7_1A7E_5EED_C0DE;

/// Gueltigkeitspruefung von `MOSAIC_DEVIATE_PROB` -- `None` = ungueltig.
/// Als eigene reine Funktion, damit die Pruefung isoliert testbar bleibt: der
/// Getter darunter cached prozessweit (OnceLock), zwei Werte im selben
/// Testprozess sind ueber ihn nicht pruefbar (bekanntes Muster, siehe
/// `net_mcts::read_f64_env`-Tests).
pub(super) fn sanitize_deviate_prob(raw: f64) -> Option<f64> {
    (0.0..=1.0).contains(&raw).then_some(raw)
}

/// Gueltigkeitspruefung von `MOSAIC_DEVIATE_CANDIDATES` -- `None` = ungueltig.
/// Unter 2 Kandidaten gibt es nichts zu filtern (der einzige gezogene Zug
/// waere automatisch der "beste"), das ist keine Abweichungsregel mehr.
pub(super) fn sanitize_deviate_candidates(raw: f64) -> Option<usize> {
    (raw.is_finite() && raw >= 2.0).then(|| raw.round() as usize)
}

/// Wahrscheinlichkeit je Partie, dass ueberhaupt abgewichen wird
/// (`MOSAIC_DEVIATE_PROB`). Default `0.0` = AUS = byte-identisches
/// Bestandsverhalten, und zwar im starken Sinn: bei `0.0` wird KEINE einzige
/// Zufallszahl zusaetzlich gezogen (siehe [`deviation_site`]s Fruehausstieg),
/// der Zufallsstrom der Partie verschiebt sich also nicht. KataGo faehrt 0,05.
/// Ausserhalb `[0,1]` -> Default mit EINMALIGER Warnung (OnceLock).
pub(crate) fn deviate_prob() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let raw = crate::net_mcts::read_f64_env("MOSAIC_DEVIATE_PROB", 0.0);
        sanitize_deviate_prob(raw).unwrap_or_else(|| {
            eprintln!("⚠️  MOSAIC_DEVIATE_PROB={raw} liegt nicht in [0,1] -- Abweichung bleibt AUS (0.0).");
            0.0
        })
    })
}

/// Zahl der gleichverteilt gezogenen Kandidaten je Abweichung
/// (`MOSAIC_DEVIATE_CANDIDATES`, Default `6`).
///
/// KataGo zieht je Abweichung "between 3 and 10 moves"; wir nehmen EINEN
/// festen Wert. Begruendung: die Paper-Spanne ist selbst eine Ziehung, also
/// eine zweite Zufallsquelle, die den Determinismus-Nachweis verbreitert,
/// ohne dem Zweck etwas hinzuzufuegen -- gebraucht wird "breit ziehen, billig
/// filtern", und das leistet jede feste Breite in diesem Bereich. Ein fester
/// Wert macht ausserdem die Kosten je Abweichung exakt vorhersagbar (genau
/// `n` Netzbewertungen) und die Ziehung ohne Netz testbar. 6 liegt in der
/// Mitte der Paper-Spanne; dass eine gezogene Breite messbar besser waere,
/// wird hier nicht behauptet und ist nicht gemessen.
/// `< 2`/nicht endlich -> Default mit EINMALIGER Warnung.
pub(crate) fn deviate_candidates() -> usize {
    static CELL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let raw = crate::net_mcts::read_f64_env("MOSAIC_DEVIATE_CANDIDATES", 6.0);
        sanitize_deviate_candidates(raw).unwrap_or_else(|| {
            eprintln!(
                "⚠️  MOSAIC_DEVIATE_CANDIDATES={raw} ist < 2 oder unlesbar -- verwende Default 6."
            );
            6
        })
    })
}

/// Distinguisher fuer den Strom des NEUZIEHENS der Weg-C-Stelle
/// (`PREREG_deviation_diversity_rebuild.md` par.3, Knopf 1). Eigener Strom,
/// damit eine Partie, deren erste Stelle genug Auswahl hat, mit aktivem Knopf
/// bitgleich zum Bestand bleibt: der Strom von [`deviation_site`] wird nicht
/// weiter verbraucht.
pub(super) const DEVIATE_REDRAW_DISTINGUISHER: u64 = 0x0DE7_4ED4_A3C0_0001;

/// Gueltigkeitspruefung von `MOSAIC_DEVIATE_MIN_LEGAL` -- `None` = ungueltig.
/// Ganzzahl `>= 0`; 0 = aus.
pub(super) fn sanitize_deviate_min_legal(raw: f64) -> Option<usize> {
    (raw.is_finite() && raw >= 0.0 && raw.fract() == 0.0).then(|| raw as usize)
}

/// Mindestzahl an Optionen EINSCHLIESSLICH des Suchzugs, die eine Weg-C-Stelle
/// braucht (`MOSAIC_DEVIATE_MIN_LEGAL`, Default 0 = aus = Bestand).
/// `PREREG_deviation_diversity_rebuild.md` par.3: an einer Zweierwahl ist der
/// Abweichzug erzwungen (eine einzige Alternative, nichts zu ziehen und nichts
/// zu filtern); mit Schwelle 3 wird die Stelle dort verworfen und weiter hinten
/// in derselben Runde neu gezogen ([`redraw_index`]). Gilt NUR fuer Weg C, der
/// Ausflug bleibt unberuehrt. Ungueltig -> 0 mit EINMALIGER Warnung.
pub(crate) fn deviate_min_legal() -> usize {
    static CELL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let raw = crate::net_mcts::read_f64_env("MOSAIC_DEVIATE_MIN_LEGAL", 0.0);
        sanitize_deviate_min_legal(raw).unwrap_or_else(|| {
            eprintln!(
                "⚠️  MOSAIC_DEVIATE_MIN_LEGAL={raw} ist keine Ganzzahl >= 0 -- Neuziehen bleibt AUS (0)."
            );
            0
        })
    })
}

/// Ob die getroffene Weg-C-Stelle verworfen wird: zu wenig Optionen
/// (`pool_len` Alternativen plus Suchzug) fuer die Schwelle `min_legal`.
/// `min_legal == 0` ist immer `false` (Knopf aus).
pub(super) fn deviation_needs_redraw(min_legal: usize, pool_len: usize) -> bool {
    min_legal > 0 && pool_len + 1 < min_legal
}

/// Neuer Index der Weg-C-Stelle in DERSELBEN Runde nach dem `k`-ten Verwerfen
/// (k ab 1): aktueller Index plus Y, Y geometrisch auf {1, 2, ...} mit
/// `DEVIATE_DECAY[runde]`. Wegen der Gedaechtnislosigkeit der geometrischen
/// Verteilung ist das genau die Bestandsziehung des Index, bedingt auf
/// "groesser als der verworfene" (HERLEITUNG, par.3). Immer echt groesser; endet
/// die Runde vorher, weicht die Partie nicht ab. Reine Funktion von
/// `(game_seed, k, round, current_index)`.
pub(super) fn redraw_index(game_seed: u64, k: u64, round: u32, current_index: u64) -> u64 {
    let mut rng = StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
        game_seed ^ DEVIATE_REDRAW_DISTINGUISHER,
        k,
    ));
    let decay = DEVIATE_DECAY[(round.clamp(1, 5) - 1) as usize];
    current_index.saturating_add(deviation_index_in_round(decay, &mut rng))
}

/// Rundenmassen der Abweichungsstelle (`PREREG_start_position_seeding.md`
/// par.9h): Rundenprofil mal gemessene Aktionsmasse der Runde, normiert auf
/// Summe 1. Index 0 = Runde 1.
///
/// HERKUNFT DIESER ZEHN ZAHLEN (eigene Messung 2026-09-07, zusammen mit
/// [`DEVIATE_DECAY`] darunter; Sonde
/// `tools/probes/action_count_profile_probe.py`, Artefakt
/// `evaluations/artifacts/action_count_profile.json`):
/// - **Grundmenge:** Records mit `phase == "drafting"` OHNE die
///   Eroeffnungsplatzierung (Nutzer-Vorgabe 2026-09-07 "den eroeffnungszug
///   lass aussen vor"; erkennbar daran, dass der einzige Aktionstyp `dome`
///   ist).
/// - **Einheit:** `len(valid_actions)` je Entscheidung.
/// - **n = 501.914** Entscheide aus **4.000 Partien** des Korpus
///   `v23-b01-policy` (Netz-Self-Play mit aktiver Policy).
///
/// Runde 5 hat Masse 0, weil das Rundenprofil dort 0 ist (dort rechnet
/// ohnehin der exakte Loeser) -- [`deviation_round`] schliesst
/// Null-Massen STRUKTURELL aus, nicht nur statistisch.
///
/// Ersetzt seit 2026-09-07 die Exponentialverteilung mit Mittelwert 30
/// (Knopf ersatzlos entfallen, Name im Registry-Eintrag von
/// `MOSAIC_DEVIATE_PROB`): fuer die 30 gab es keine Herleitung, diese zehn
/// Zahlen sind gemessen.
pub(super) const DEVIATE_ROUND_MASS: [f64; 5] = [0.448, 0.280, 0.189, 0.083, 0.0];

/// Geometrischer Zerfall der Aktionszahl INNERHALB der Runde, je Runde
/// (`PREREG_start_position_seeding.md` par.9h). Index 0 = Runde 1.
///
/// Herkunft: dieselbe Messung wie [`DEVIATE_ROUND_MASS`] (Grundmenge,
/// Einheit und n stehen dort). Die Rate kommt je Runde aus einer Regression
/// auf den LOGARITHMUS der Median-Aktionszahl je Index; R2 liegt zwischen
/// 0,966 und 0,990.
///
/// Die Form ist weitgehend SPIELERUNABHAENGIG (Gegenprobe an zwei weiteren
/// Korpora, je 4.000 Partien): hv2 (Heuristik) liefert 0,1650 / 0,1604 /
/// 0,1438 / 0,1604 / 0,2526 bei Massen 0,417 / 0,291 / 0,206 / 0,086; der
/// argmax-Wertkorpus weicht nur in Runde 1 ab (lambda 0,1016, R2 0,698).
/// Runde 5 ist ueber alle drei Korpora stabil bei 0,252 bis 0,255 -- sie
/// wird ueber die Masse 0 aber ohnehin nie gezogen; ihr Eintrag steht nur
/// da, damit die beiden Tabellen dieselbe Form haben.
pub(super) const DEVIATE_DECAY: [f64; 5] = [0.1676, 0.1530, 0.1485, 0.1483, 0.2518];

/// Zieht die RUNDE der Abweichungsstelle proportional zu `mass`
/// (1-basierte Rundennummer). Reine Funktion, isoliert testbar.
///
/// Runden mit Masse `<= 0` werden UEBERSPRUNGEN, nicht nur unwahrscheinlich
/// gemacht: der `continue` schliesst sie strukturell aus. Das ist der
/// Unterschied zu [`weighted_index`], dessen Rueckfall-Zweig
/// (`weights.len()-1`) bei Gleitkomma-Rest ausgerechnet die LETZTE Runde
/// liefern wuerde -- und die hat hier Masse 0.
///
/// `None` nur bei durchweg nicht-positiven Massen (kann mit
/// [`DEVIATE_ROUND_MASS`] nicht vorkommen, ist aber als Parameter moeglich).
pub(super) fn deviation_round<R: Rng + ?Sized>(mass: &[f64; 5], rng: &mut R) -> Option<u32> {
    let total: f64 = mass.iter().filter(|w| **w > 0.0).sum();
    if !(total > 0.0) {
        return None;
    }
    let mut r = rng.random::<f64>() * total;
    let mut last_positive: Option<usize> = None;
    for (i, &w) in mass.iter().enumerate() {
        if w <= 0.0 {
            continue;
        }
        last_positive = Some(i);
        r -= w;
        if r <= 0.0 {
            return Some(i as u32 + 1);
        }
    }
    // Gleitkomma-Rest: die letzte Runde MIT positiver Masse gewinnt.
    last_positive.map(|i| i as u32 + 1)
}

/// Zieht den 1-BASIERTEN Index der Abweichungsstelle INNERHALB der Runde,
/// geometrisch mit Rate `decay`. Reine Funktion, isoliert testbar.
///
/// `floor(Exp(rate)) + 1` ist genau die geometrische Verteilung auf
/// `{1,2,3,...}` mit `P(X = 1) = 1 - exp(-rate)` -- dieselbe
/// Inversionsmethode wie in der abgeloesten Exponential-Fassung: `u ~
/// U[0,1)`, `1-u` liegt in `(0,1]`, `ln` davon ist nie `-inf`.
///
/// Ein Index JENSEITS des Rundenendes ist zulaessig und bedeutet: diese
/// Partie weicht nicht ab (par.9h). Der Aufrufer prueft das nicht, die
/// Spielschleife trifft die Stelle dann schlicht nie. Groessenordnung
/// (HERGELEITET aus den Konstanten, nicht gemessen): `exp(-rate * indizes)`,
/// bei Rate 0,168 und typisch 26 Indizes rund 1 %.
pub(super) fn deviation_index_in_round<R: Rng + ?Sized>(decay: f64, rng: &mut R) -> u64 {
    debug_assert!(decay > 0.0, "Zerfallsrate muss positiv sein, war {decay}");
    let u: f64 = rng.random::<f64>();
    let x = -(1.0 - u).ln() / decay;
    (x.floor().max(0.0) as u64).saturating_add(1)
}

/// WO in DIESER Partie abgewichen wird: `Some((runde, index_in_runde))`,
/// `None` = gar nicht. Reine Funktion von `(game_seed, prob)` -- ohne Netz,
/// ohne Spielzustand, ohne fremden RNG, deshalb isoliert testbar.
///
/// `index_in_runde` zaehlt wie `round_move_index` in [`unified_game_loop`]:
/// echte Drafting-Entscheide INNERHALB der Runde, 1-basiert, beide Spieler
/// zusammen, OHNE die Eroeffnungsplatzierung (sie laeuft im
/// `start_tile_pending`-Zweig und erhoeht keinen der beiden Zaehler) --
/// exakt die Grundmenge und Einheit, ueber der [`DEVIATE_ROUND_MASS`] und
/// [`DEVIATE_DECAY`] gemessen sind.
///
/// DETERMINISMUS (`PREREG_search_rng_split.md`-Muster): alle drei Ziehungen
/// (ob / welche Runde / welcher Index) kommen aus EINEM aus `game_seed`
/// ABGELEITETEN Strom -- `derive_search_seed` auf den mit
/// [`DEVIATE_SEED_DISTINGUISHER`] verxorten Seed, Zaehler `0` (der Zaehler
/// der Suche ist `move_number` und 1-basiert, die 0 ist also frei). Der
/// Partie-RNG bleibt damit auch bei AKTIVER Abweichung voellig unberuehrt;
/// ein Lauf mit gleichem Seed bleibt reproduzierbar, und was sich
/// unterscheidet, ist ausschliesslich die gespielte Aktion.
///
/// `prob <= 0.0` (Default): `None` OHNE jede Ziehung -- der Fruehausstieg
/// steht VOR dem `StdRng`-Aufbau. Das ist die wichtigste Eigenschaft dieser
/// Aenderung (Bestand bleibt bitidentisch).
///
/// Erreicht die Partie die gezogene Runde nicht oder endet die Runde vor dem
/// gezogenen Index, weicht diese Partie NICHT ab -- zulaessig und gewollt
/// (par.9h, rund 1 %).
pub(super) fn deviation_site(game_seed: u64, prob: f64) -> Option<(u32, u64)> {
    if !(prob > 0.0) {
        return None;
    }
    let mut rng = StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
        game_seed ^ DEVIATE_SEED_DISTINGUISHER,
        0,
    ));
    if rng.random::<f64>() >= prob {
        return None;
    }
    let round = deviation_round(&DEVIATE_ROUND_MASS, &mut rng)?;
    let index = deviation_index_in_round(DEVIATE_DECAY[round as usize - 1], &mut rng);
    Some((round, index))
}

/// Zieht `want` VERSCHIEDENE legale Aktionen gleichverteilt (ohne
/// Zuruecklegen). Gibt es hoechstens `want` legale Aktionen, kommen ALLE
/// zurueck -- in Bestandsreihenfolge und OHNE RNG-Verbrauch (es gibt dann
/// nichts zu ziehen). Reine Funktion ohne Netz und ohne Spielzustand, damit
/// die Ziehung isoliert testbar ist.
///
/// Teil-Fisher-Yates auf einem Indexvektor statt `choose_multiple`: gebraucht
/// wird nur `random_range` (dieselbe Grundoperation wie [`weighted_index`]),
/// und die Zahl der Ziehungen liegt mit `want` exakt fest.
pub(super) fn deviation_candidates_from<R: Rng + ?Sized>(
    actions: &[Action],
    want: usize,
    rng: &mut R,
) -> Vec<Action> {
    if want >= actions.len() {
        return actions.to_vec();
    }
    let mut idx: Vec<usize> = (0..actions.len()).collect();
    for i in 0..want {
        let j = i + rng.random_range(0..(idx.len() - i));
        idx.swap(i, j);
    }
    idx.truncate(want);
    idx.into_iter().map(|i| actions[i].clone()).collect()
}

/// Die Abweichung selbst: Kandidaten ziehen, je EINE Netzbewertung ihres
/// FOLGEZUSTANDS, die beste Aktion zurueckgeben. `None`, wenn es nichts zu
/// entscheiden gibt (`actions.len() < 2`) oder kein Kandidat anwendbar war --
/// der Aufrufer behaelt dann die Aktion der Suche.
///
/// Perspektive: [`crate::net_mcts::net_leaf_eval`] liefert
/// `[Gewinnwahrscheinlichkeit Brett 0, Brett 1]`, unabhaengig davon, wer im
/// Folgezustand am Zug ist (belegt durch
/// `net_mcts::tests::net_leaf_eval_is_invariant_to_which_player_is_flagged_current`).
/// Bewertet wird deshalb der Eintrag des ABWEICHENDEN Spielers.
///
/// Der Folgezustand entsteht ueber [`apply_chosen_action`] auf einem Klon --
/// genau der Apply-Pfad der Netz-Spielpfade (`apply_via_chosen_action`),
/// damit der bewertete Zustand derselbe ist, der bei dieser Wahl auch
/// wirklich entstuende. Ein `Err` waere ein Engine-Bug (`actions` kommt aus
/// `drafting_actions`) und UEBERSPRINGT den Kandidaten, statt die Partie zu
/// reissen.
///
/// Bewertet wird in EINER Welt aus Sicht von `player`: der Klon wird einmal determinisiert
/// (`determinize_hidden_information_for`, derselbe Rumpf wie an der Suchwurzel), dann laufen alle Kandidaten darauf.
/// Sonst saehe das Netz ein verdecktes Bonusplaettchen oder die oberste Stapelplatte, sobald ein Kandidat sie aufdeckt
/// (Review 2026-12-28 Nr. 2). Gemischt wird NACH der Kandidatenziehung, die Kandidaten bleiben also dieselben.
///
/// `want` wird auf `>= 2` angehoben: `deviate_candidates` laesst kleinere
/// Werte gar nicht erst durch, aber die Funktion soll auch bei direktem
/// Aufruf nicht in die "ein Kandidat ist automatisch der beste"-Entartung
/// laufen.
///
/// `exclude` (2026-09-09, `PREREG_start_position_seeding.md` par.9k): die
/// Aktion, VON DER abgewichen werden soll -- der Zug der Suche. Sie wird VOR
/// der Ziehung aus der Kandidatenmenge entfernt, sonst kann die "Abweichung"
/// genau den Suchzug reproduzieren. Gemessen am v26-Material war das in 11 %
/// der Ausfluege der Fall (n = 200 Paare), womit die Zusage aus par.9i
/// ("genau EIN Zug anders") nur fuer 89 % galt. Bleibt nach dem Ausschluss
/// keine Aktion uebrig, kommt `None` zurueck -- beim Ausflug greift dann der
/// Dubletten-Waechter in `run_net_self_play` und verwirft ihn.
///
/// **Bit-Identitaet zum Bestand gilt hier NICHT.** Die Ziehlogik und der
/// RNG-Aufruf sind unveraendert, aber sie laufen auf der um eine Aktion
/// verkuerzten Liste: sobald der Suchzug gezogen worden WAERE, faellt die
/// Ziehung anders aus, und damit auch der Rest der Partie. Das ist
/// beabsichtigt und in par.9k registriert; die Erzeugung nach dem Einfrieren
/// von v27-b01 darf sich an dieser Stelle aendern. Mit `exclude = None`
/// (nur Tests) ist das Verhalten unveraendert.
pub(super) fn deviation_best_action<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    actions: &[Action],
    player: usize,
    want: usize,
    exclude: Option<&Action>,
    rng: &mut R,
) -> Option<Action> {
    if actions.len() < 2 {
        return None;
    }
    // Kandidatenmenge OHNE den Suchzug. `exclude = None` laesst `actions`
    // unangetastet (Bestandsverhalten, kein Klon der Liste).
    let filtered: Vec<Action>;
    let pool: &[Action] = match exclude {
        None => actions,
        Some(x) => {
            filtered = actions.iter().filter(|a| *a != x).cloned().collect();
            &filtered
        }
    };
    if pool.is_empty() {
        return None;
    }
    let candidates = deviation_candidates_from(pool, want.max(2), rng);
    let mut world = state.clone();
    crate::net_mcts::determinize_hidden_information_for(&mut world, player, rng);
    let mut best: Option<(f64, Action)> = None;
    for a in candidates {
        let mut probe = Game {
            state: world.clone(),
        };
        if apply_chosen_action(&mut probe, a.clone()).is_err() {
            continue;
        }
        let v = crate::net_mcts::net_leaf_eval(net, &probe.state)[player];
        let better = match &best {
            None => true,
            Some((bv, _)) => v > *bv,
        };
        if better {
            best = Some((v, a));
        }
    }
    best.map(|(_, a)| a)
}

// ── Weg B: Ausflug-Reservoir der Self-Play-Erzeugung ─────────────────────────
//
// `PREREG_start_position_seeding.md` par.9/par.9a/par.9b/par.9f. Ein AUSFLUG
// ist KEINE Abweichung IN der Hauptpartie (das ist Weg C oben), sondern eine
// ZWEITE, vollstaendige Partie: an GENAU EINER Stelle wird der Zustand
// geklont ("Stellung A"), die Hauptpartie laeuft von dort UNBEIRRT weiter,
// und vom Klon laeuft (NACH der Hauptpartie, im selben Thread, siehe
// `run_net_self_play`) eine eigene Partie bis zum regulaeren Ende.
//
// UMBAU 2026-09-07 (Nutzer-Auftrag): der Ausflug SAMPELT NICHT MEHR. Er
// weicht an seinem ERSTEN Halbzug GENAU EINMAL ab (`deviation_best_action`,
// dieselbe Funktion wie Weg C) und spielt danach greedy bis zum echten
// Partieende. Vorher sampelte er zwoelf (den Default seines eigenen
// tau-Knopfs, ersatzlos entfallen -- der Name steht im Registry-Eintrag von
// `MOSAIC_EXCURSION_PROB`)
// Halbzuege ab seinem Start -- das verfehlte den Zweck: das Value-Ziel des
// Ausflugs soll der Wert der abgewichenen Stellung unter GUTEM Spiel sein
// (par.9a/par.17), und jeder gesampelte Halbzug nach der Abzweigung verzerrt
// genau das. Der Knopf ist ersatzlos entfallen, siehe
// `EXCURSION_TAU_ARGMAX_FROM_MOVE`.
//
// Die Abzweigstelle wird waehrend der Hauptschleife per GEWICHTETEM
// Reservoir-Sampling gezogen (Nutzer-Spezifikation 2026-09-07 09:20):
// Gewicht = Rundenprofil (Value-Kopf-Unsicherheit, `excursion::round_profile_weight`)
// * Zahl der legalen Aktionen an diesem Halbzug. Sequenzielles Verfahren
// (Reservoir-Groesse 1): `S += w_i`, mit Wahrscheinlichkeit `w_i / S` wird
// der aktuelle Kandidat ersetzt -- das liefert am Ende exakt eine Ziehung
// proportional zu den Gewichten ueber die GANZE Partie, ohne die Gesamtsumme
// vorher zu kennen (die Aktionszahl ist erst beim Spielen bekannt).
