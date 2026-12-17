//! Rückgabe-Reihenfolge der Kuppelplatten, auch die zufällige Streuung (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Hoechstzahl an Restplatten, ueber die Modus 1 wirklich permutiert -- 3,
/// also hoechstens `3! = 6` Kandidaten (die Kostenzusage aus par.4). Eine
/// Ziehserie kann laenger werden (`MAX_STACK_PEEKS = 20`), und `n!` waere
/// dort keine Wahl mehr, sondern ein Haenger. Permutiert wird der KOPF der
/// Ziehreihenfolge, weil genau er zuerst wieder oben liegt; der Schwanz
/// bleibt in Ziehreihenfolge.
pub(crate) const RETURN_ORDER_MAX_PERMUTED: usize = 3;

/// Alle Permutationen von `items`, lexikographisch nach INDEX -- die erste
/// ist damit immer die Eingabereihenfolge (= Ziehreihenfolge), worauf sich
/// die Gleichstandsregel von [`best_scored_index`] stuetzt. Leere oder
/// einelementige Eingabe ergibt genau EINE Reihenfolge.
pub(super) fn order_permutations(items: &[usize]) -> Vec<Vec<usize>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut out = Vec::new();
    for i in 0..items.len() {
        let mut rest: Vec<usize> = Vec::with_capacity(items.len() - 1);
        rest.extend_from_slice(&items[..i]);
        rest.extend_from_slice(&items[i + 1..]);
        for mut tail in order_permutations(&rest) {
            let mut one = Vec::with_capacity(items.len());
            one.push(items[i]);
            one.append(&mut tail);
            out.push(one);
        }
    }
    out
}

/// Kandidaten-Reihenfolgen fuer Modus 1: die Permutationen des Kopfes
/// (hoechstens [`RETURN_ORDER_MAX_PERMUTED`] Platten), jeweils mit
/// unveraendertem Schwanz. Erster Kandidat = Ziehreihenfolge.
pub(super) fn return_order_candidates(drawn_rest: &[usize]) -> Vec<Vec<usize>> {
    let head_len = drawn_rest.len().min(RETURN_ORDER_MAX_PERMUTED);
    let (head, tail) = drawn_rest.split_at(head_len);
    order_permutations(head)
        .into_iter()
        .map(|mut p| {
            p.extend_from_slice(tail);
            p
        })
        .collect()
}

/// Gewinner aus Kandidatenwerten: groesster Wert, bei GLEICHSTAND der erste.
/// Weil Kandidat 0 die Ziehreihenfolge ist, faellt ein Gleichstand damit auf
/// den Bestand zurueck (par.4). Leere Eingabe -> 0 (der Aufrufer hat dann
/// ohnehin nur die Ziehreihenfolge). Ein `NaN` ueberholt nie einen echten
/// Wert (`>` ist gegen `NaN` immer falsch); steht es an Position 0, bleibt es
/// stehen -- und das ist wieder die Ziehreihenfolge, also derselbe sichere
/// Rueckfall wie beim Gleichstand.
pub(super) fn best_scored_index(values: &[f64]) -> usize {
    let mut best = 0usize;
    for (i, v) in values.iter().enumerate().skip(1) {
        if *v > values[best] {
            best = i;
        }
    }
    best
}

/// Handregel-Wert EINER zurueckzulegenden Platte fuer ihren Rueckleger
/// (Modus 2, par.4: "Farbtreffer fuer offene Musterreihen, Spezialfelder").
/// Bewusst einfach und NICHT gefittet -- je Feld der Platte:
///
/// * `Special` zaehlt 2 (das Spezialfeld zahlt beim Freischalten Bonuspunkte
///   aus, `dome.rs::try_unlock_special`),
/// * `Wild` zaehlt 1 (nimmt jede Farbe an, also Flexibilitaet -- dieselbe
///   Gewichtung wie in [`best_eval_for_tile`], wo Wild-Felder einzeln zaehlen),
/// * `Normal` zaehlt 1, wenn der Rueckleger eine Musterreihe hat, die auf
///   genau diese Farbe gebunden ist (`line.color == Some(c)`) -- gleich, ob
///   sie noch fuellt oder schon voll ist: in beiden Faellen sucht diese Farbe
///   eine Zielzelle.
///
/// Kein Netz, kein RNG, kein Klon des Zustands -- damit auch fuer die
/// Heuristik-Seiten brauchbar (par.4; der Anker bleibt trotzdem bei Modus 0).
pub(super) fn return_order_tile_score(state: &GameState, pi: usize, tile: &crate::dome::DomeTile) -> i64 {
    let lines = &state.players[pi].pattern_lines;
    let mut score = 0i64;
    for space in &tile.spaces {
        match space.space_type {
            SpaceType::Special => score += 2,
            SpaceType::Wild => score += 1,
            SpaceType::Normal => {
                if let Some(c) = space.required_color {
                    if lines.iter().any(|l| l.color == Some(c)) {
                        score += 1;
                    }
                }
            }
        }
    }
    score
}

/// Die Rueckgabe-Reihenfolge fuer den laufenden Stapelzug
/// (`PREREG_dome_return_order.md` par.4).
///
/// `state` ist der Zustand VOR dem Zug (`pending_stack_draw` gefuellt),
/// `chosen_id` die behaltene Platte. Zurueck kommt immer eine gueltige
/// Permutation der uebrigen gezogenen Platten (`game.rs:244-256` prueft das
/// als Multiset).
///
/// * Modus 0: Ziehreihenfolge. Bitidentisch zum Bestand -- kein Klon, kein
///   Netzaufruf, keine Zufallszahl.
/// * Modus 1: je Kandidat (hoechstens sechs, siehe
///   [`return_order_candidates`]) der Folgezustand auf einem KLON ueber
///   dieselben zwei `apply_drafting`-Stufen wie der echte Zug, damit
///   `execute_draw_from_stack` den Block per `note_dome_pool_return` in
///   GENAU dieser Reihenfolge eintraegt; bewertet mit
///   [`crate::net_mcts::net_leaf_eval`], Eintrag des RUECKLEGERS. Ohne Netz
///   (`net == None`) faellt der Modus auf die Ziehreihenfolge zurueck.
/// * Modus 2: absteigend nach [`return_order_tile_score`], STABIL -- bei
///   gleichem Wert bleibt die Ziehreihenfolge stehen. Beste Platte an
///   Position 0 (siehe Modul-Kommentar oben: Position 0 kommt zuerst wieder).
///
/// **Perspektive in Modus 1** (am Code geprueft, nicht geraten):
/// `net_leaf_eval` liefert `[Gewinnwahrscheinlichkeit Brett 0, Brett 1]`
/// (net_mcts.rs: `raw = if state.current_player == 0 { [mover_val, other_val] }
/// else { [other_val, mover_val] }`), unabhaengig davon, wer im Folgezustand
/// am Zug ist -- genau das Muster von [`deviation_best_action`]. Deshalb
/// `[returner]` und nicht `net_tiling_tiebreak_value`: dessen
/// `debug_assert_eq!(final_state.current_player, pi)` waere hier VERLETZT, weil
/// der Stapelzug den Spieler wechselt (`switch_player` im letzten
/// `DrawStack`-Aufruf) -- nach der Rueckgabe ist der GEGNER am Zug.
///
/// **Reichweite seit 2026-09-18** (`PREREG_dome_return_order.md` par.12.9):
/// der Entscheider sitzt allein im Aufloeser. Eine Seite mit aktivem
/// Knoten-Tor erreicht ihn nicht mehr -- dort waehlt der Rueckgabeknoten, und
/// `return_order_mode` ist fuer sie ohne Wirkung. Unter
/// `MOSAIC_STACK_DRAW_RESEARCH=1` gilt das schon fuer jede Seite.
pub(crate) fn choose_return_order(
    state: &GameState,
    chosen_id: usize,
    slot_row: usize,
    slot_col: usize,
    rotation: u32,
    mode: u8,
    net: Option<&Net>,
) -> Vec<usize> {
    let drawn_rest: Vec<usize> = state
        .pending_stack_draw
        .iter()
        .filter(|t| t.tile_id != chosen_id)
        .map(|t| t.tile_id)
        .collect();
    // Nichts zu waehlen: keine oder genau eine Restplatte.
    if mode == 0 || drawn_rest.len() < 2 {
        return drawn_rest;
    }
    let returner = state.current_player;
    match mode {
        1 => {
            let Some(net) = net else { return drawn_rest };
            let candidates = return_order_candidates(&drawn_rest);
            let mut values: Vec<f64> = Vec::with_capacity(candidates.len());
            for cand in &candidates {
                let mut probe = Game { state: state.clone() };
                // K2 (Tor an, vor dem Aufhoeren): die Probe hoert erst auf,
                // sonst lehnt `apply_drafting` die Wahl ab. Bei Tor aus No-Op.
                if crate::game::can_stop_draw_stack(&probe.state) {
                    let _ = probe.apply_drafting(&Action::StopDrawStack);
                }
                let mv = DrawFromStackMove {
                    chosen_id,
                    slot_row,
                    slot_col,
                    // Platzhalter wie im echten Zug: Stufe 1 traegt die
                    // Rotation nicht, Stufe 2 setzt sie.
                    rotation: 0,
                    return_order: cand.clone(),
                };
                let ok = probe.apply_drafting(&Action::ChooseDrawStackSlot(mv)).is_ok()
                    && probe.apply_drafting(&Action::ChooseDomeRotation(rotation)).is_ok();
                // Ein `Err` waere ein Engine-Bug (die Reihenfolge ist per
                // Konstruktion eine gueltige Permutation) und schliesst den
                // Kandidaten aus, statt die Partie zu reissen -- dieselbe
                // Disziplin wie in `deviation_best_action`.
                values.push(if ok {
                    crate::net_mcts::net_leaf_eval(net, &probe.state)[returner]
                } else {
                    f64::NEG_INFINITY
                });
            }
            candidates[best_scored_index(&values)].clone()
        }
        _ => {
            // Modus 2. `sort_by_key` ist STABIL (Rust-Vertrag), der
            // Schluessel ist negiert -- absteigend nach Wert, bei Gleichstand
            // bleibt die Ziehreihenfolge stehen.
            let mut ranked = drawn_rest;
            let score_of = |id: usize| -> i64 {
                state
                    .pending_stack_draw
                    .iter()
                    .find(|t| t.tile_id == id)
                    .map_or(0, |t| return_order_tile_score(state, returner, t))
            };
            ranked.sort_by_key(|&id| -score_of(id));
            ranked
        }
    }
}

// ── Erzeugungs-Streuung der Rueckgabe-Reihenfolge ────────────────────────────
//
// `PREREG_dome_return_order.md` par.11 ("DER WEG AUS DEM HENNE-EI",
// Nutzer-Vorschlag 2026-09-14). Der ENTSCHEIDER-Knopf `return_order_mode`
// (par.4) war bei der v29-Erzeugung aus; im Korpus steht darum konstant die
// Ziehreihenfolge, und ein A/B an so einem Netz kann die Wirkung der
// Reihenfolge gar nicht zeigen (par.10). Dieser Knopf dreht die Richtung um:
// er verbessert den Entscheider NICHT, sondern legt dem Netz ueberhaupt erst
// Beispiele hin, aus denen die Wirkung lernbar ist -- dieselbe Bauform wie
// die Startkuppel-Streuung (`MOSAIC_START_SLOT_RANDOM_P`,
// `sample_random_start_slot` weiter unten).
//
// DREI Unterschiede zur Startkuppel, alle drei aus par.11:
//   1. KEIN Permutations-Deckel. `RETURN_ORDER_MAX_PERMUTED = 3` existiert
//      nur, weil das AUFZAEHLEN der Kandidaten `n!` kostet (Kommentar oben).
//      Eine EINZELNE Zufallspermutation zaehlt nichts auf -- gemischt wird
//      der ganze Rest, auch bei langen Ziehserien (`MAX_STACK_PEEKS = 20`).
//   2. `policy_target_valid` bleibt UNBERUEHRT. Bei der Startkuppel war die
//      gewaehlte AKTION zufaellig, deshalb dort `policy_target_valid = false`.
//      Hier ist nur ein Nebenaspekt DERSELBEN Aktion zufaellig: der Zug
//      `ChooseDrawStackSlot` bleibt derselbe, und die Reihenfolge hat gar
//      keine Policy-Dimension (par.2, `features.rs:1444-1470` kodiert sie
//      nicht). Policy-Ziel und Value-Labels bleiben gueltig -- genau sie sind
//      der Zweck der Streuung.
//   3. Der Zufall kommt NICHT aus dem Partie-RNG, sondern aus einem je
//      Halbzug abgeleiteten Strom (`derive_search_seed`, siehe
//      [`RETURN_ORDER_SEED_DISTINGUISHER`]) -- Begruendung dort.

/// Stromindex der Rueckgabe-Streuung (`PREREG_search_rng_split.md`-Muster).
/// EIGENER Wert, weder [`DEVIATE_SEED_DISTINGUISHER`] noch
/// [`EXCURSION_SEED_DISTINGUISHER`]: alle drei ziehen mit demselben Zaehler
/// (`move_number`), ein geteilter Distinguisher wuerde ihre Zuege koppeln.
///
/// WARUM DIESER WEG UND NICHT DER PARTIE-RNG (der Bau-Entscheid, par.11 laesst
/// beides zu): `unified_game_loop`s eigene Doku legt fest, dass der Partie-RNG
/// NUR fuer echte Spielzustands-Ereignisse zustaendig ist (`Game::start`,
/// `EndTiling`-Refill, Label-Sampling) und jede Entscheidungs-Zufallszahl aus
/// dem je Entscheid abgeleiteten Strom kommt. Das hat hier drei konkrete
/// Folgen:
///   * die Partie bleibt seed-reproduzierbar (Seed + Halbzug bestimmen die
///     Permutation vollstaendig, auch ueber `rayon`-Parallelitaet hinweg);
///   * der Partie-Strom verschiebt sich AUCH BEI `p > 0` nicht -- Aufbau,
///     Nachfuellen und Labels laufen Zug fuer Zug wie im Bestandsarm, der
///     einzige Unterschied zwischen den Armen ist die Reihenfolge selbst;
///   * keine oeffentliche Signatur muss einen RNG tragen. Herunter wandert ein
///     `u64`, herauf eine `Cell<bool>` -- und die Nebenausgabe braucht der
///     Record ohnehin, gleich woher der Zufall kaeme.
/// Verschiedene Partien liefern verschiedene Permutationen (verschiedener
/// `game_seed`), verschiedene Halbzuege derselben Partie ebenfalls
/// (verschiedener `move_number`) -- das ist die Streuung, um die es geht.
pub(super) const RETURN_ORDER_SEED_DISTINGUISHER: u64 = 0x2E70_2DE2_5EED_C0DE;

/// Eigener Strom fuer die Streuung im KNOTEN-Weg (2026-09-19). MUSS von
/// [`RETURN_ORDER_SEED_DISTINGUISHER`] verschieden sein: beide koennen im selben
/// Halbzug nicht feuern, aber ein gemeinsamer Wert haette dieselbe Muenze fuer
/// zwei verschiedene Entscheide -- die Auflage aus `net_mcts.rs` zu den
/// Distinguishern ist "ein EIGENER Wert je Verbraucher".
pub(super) const RETURN_ORDER_NODE_SEED_DISTINGUISHER: u64 = 0x2E70_4E0D_5EED_C0DE;

/// Alles, was die Rueckgabe-Streuung EINES Halbzugs braucht (par.11).
///
/// `None` an der Aufrufstelle heisst "Bestand" -- so bei JEDEM Aufrufer
/// ausser dem aufzeichnenden Zweig von [`unified_game_loop`]. Der Knopf ist
/// ein reiner ERZEUGUNGS-Knopf: Arena, Gating, Referee und `py.rs` bauen ihn
/// nie, lesen ihn nicht und bleiben damit Bestand (gleiche Abgrenzung wie bei
/// `MOSAIC_START_SLOT_RANDOM_P`, das nur in `start_placement_step` wirkt).
#[derive(Clone, Copy)]
pub(crate) struct ReturnOrderRandom<'a> {
    /// Wahrscheinlichkeit JE RUECKGABE mit mindestens
    /// [`RETURN_ORDER_MIN_REST`] Restplatten.
    ///
    /// **OFFEN, par.11b Punkt 2/3 ist NICHT gebaut:** registriert ist "Muenze
    /// EINMAL JE PARTIE, Gelegenheit per gleichgewichtetem Reservoir".
    /// Gebaut ist weiterhin die Muenze JE RUECKGABE -- die Begruendung steht
    /// bei [`return_order_round_allowed`] darunter (Reservoir-Sperre).
    pub(super) p: f64,
    /// Seed dieses Halbzugs: `derive_search_seed(game_seed ^ DISTINGUISHER,
    /// move_number)` mit [`RETURN_ORDER_SEED_DISTINGUISHER`].
    pub(super) seed: u64,
    /// Runde dieses Halbzugs (`game.state.round_number`, 1-basiert). Gestreut
    /// wird nur im Fenster aus par.11b, siehe [`return_order_round_allowed`].
    pub(super) round_number: u32,
    /// Nebenausgabe an den Record-Bau (`Cell`-Muster wie `preference_hits` und
    /// `excursion_deviated`): `true`, sobald die Muenze GEFALLEN ist -- nicht
    /// erst, wenn die gezogene Permutation von der Ziehreihenfolge abweicht.
    /// Markiert wird die BEHANDLUNG, nicht ihr Ergebnis; eine Ziehung darf die
    /// Ziehreihenfolge treffen, genau wie die Startslot-Ziehung den
    /// Bestandsslot treffen darf.
    pub(super) randomized: &'a std::cell::Cell<bool>,
}

/// Gueltigkeitspruefung von `MOSAIC_RETURN_ORDER_RANDOM_P` -- `None` =
/// ungueltig. Eigene reine Funktion wie [`sanitize_start_slot_random_p`],
/// damit die Pruefung isoliert testbar bleibt (der Getter darunter cached
/// prozessweit).
pub(super) fn sanitize_return_order_random_p(raw: f64) -> Option<f64> {
    (0.0..=1.0).contains(&raw).then_some(raw)
}

/// Erzeugungsknopf `MOSAIC_RETURN_ORDER_RANDOM_P`
/// (`PREREG_dome_return_order.md` par.11/par.11b): Wahrscheinlichkeit je
/// Rueckgabe mit mindestens [`RETURN_ORDER_MIN_REST`] Restplatten IN DEN
/// RUNDEN 1 BIS 4 ([`return_order_round_allowed`]), dass die Reihenfolge der
/// zurueckgelegten Kuppelplatten gleichverteilt gemischt wird.
///
/// **Die Muenze faellt je RUECKGABE, nicht je Partie** -- par.11b Punkt 2/3
/// ist NICHT gebaut, Begruendung bei [`return_order_round_allowed`].
///
/// Default `0.0` = AUS = bitidentisches Bestandsverhalten, und zwar im starken
/// Sinn: bei `0.0` wird der Traeger [`ReturnOrderRandom`] gar nicht erst
/// gebaut, es wird KEINE Zufallszahl gezogen und KEIN Record-Feld geschrieben.
/// Ausserhalb `[0,1]` -> Default mit EINMALIGER Warnung (OnceLock), kein
/// Panik-Abbruch -- gleiche Disziplin wie [`start_slot_random_p`].
pub(crate) fn return_order_random_p() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let raw = crate::net_mcts::read_f64_env("MOSAIC_RETURN_ORDER_RANDOM_P", 0.0);
        sanitize_return_order_random_p(raw).unwrap_or_else(|| {
            eprintln!(
                "⚠️  MOSAIC_RETURN_ORDER_RANDOM_P={raw} liegt nicht in [0,1] -- Streuung der \
                 Rueckgabe-Reihenfolge bleibt AUS (0.0)."
            );
            0.0
        })
    })
}

/// Mindestzahl der Restplatten, ab der gestreut wird (par.11b Punkt 1,
/// Nutzer 2026-09-14: *"bei 2 macht die reihenfolge wenig sinn. ab 3 kann ich
/// die reihenfolge beeinflussen"*). Bei genau zwei Restplatten gibt es zwar
/// zwei Permutationen, aber keine Reihenfolge, die der Spieler gestalten
/// koennte -- die Streuung waere dort reines Rauschen.
///
/// Die Diagnostikzeile von par.5 zaehlt weiterhin ab ZWEI Restplatten
/// (andere Grundmenge, siehe `resolve_and_apply_stack_draw_with`).
pub(super) const RETURN_ORDER_MIN_REST: usize = 3;

/// Rundenfenster der Streuung (par.11b): gestreut wird NUR in den Runden 1
/// bis 4, Runde [`crate::state::NUM_ROUNDS`] ist ausgeschlossen.
///
/// Der Grund ist MECHANIK, keine Abwaegung (Nutzer 2026-09-14: *"in runde 5
/// macht es keinen sinn, da gibt es keine mehr"*): die Rueckgabereihenfolge
/// steuert, WANN eine Platte wiederkommt; nach der letzten Runde folgt die
/// Endwertung, eine zurueckgelegte Platte kommt nie wieder an die Reihe. Eine
/// Streuung dort waere Schaden ohne Lerngewinn.
///
/// **KEINE Gewichtung der Runden 1 bis 4** (Nutzer-Entscheid par.11b): sie
/// sind gleichberechtigt, das Netz soll die Kosten selbst abschaetzen lernen.
///
/// **UND HIER STEHT DIE SPERRE zu par.11b Punkt 2/3** ("einmal je Partie,
/// Gelegenheit per gleichgewichtetem Reservoir"): das ist im Rueckgabe-Pfad
/// mit einem Reservoir NICHT erreichbar. Das Reservoir des Ausflugs
/// funktioniert, weil sein Kandidat ein ZUSTANDS-KLON ist
/// (`cell.set(Some(game.state.clone()))`) und erst NACH der Partie verbraucht
/// wird -- ein spaeterer Kandidat darf den frueheren kostenlos verdraengen,
/// weil noch nichts geschehen ist. Die Rueckgabe-Streuung wirkt dagegen
/// SOFORT auf den Kuppelstapel, und die Partie laeuft aus dem gestreuten
/// Zustand weiter: ein spaeterer Reservoir-Gewinner kann den frueheren nicht
/// mehr verdraengen. Eine gleichverteilte Wahl EINER Gelegenheit setzt die
/// Gesamtzahl der Gelegenheiten voraus, die erst am Partieende feststeht.
/// Deshalb bleibt die Muenze vorerst JE RUECKGABE -- Nutzer-Entscheid
/// ausstehend, statt hier still eine andere Semantik zu bauen.
pub(super) fn return_order_round_allowed(round_number: u32) -> bool {
    (1..crate::state::NUM_ROUNDS).contains(&round_number)
}

/// Kern der Streuung als REINE Funktion: `p` und der RNG kommen von aussen,
/// damit der Test beide Enden ohne `std::env::set_var` fahren kann (Muster
/// [`sample_random_start_slot`]).
///
/// Vertrag (die Bitidentitaets-Bedingung des Knopfs): bei `p <= 0.0` oder
/// weniger als [`RETURN_ORDER_MIN_REST`] Restplatten wird VOR jeder Ziehung
/// ausgestiegen -- kein `rng`-Griff, `None` heisst "Bestand steht". Erst bei
/// `p > 0` faellt die
/// Muenze (ein `f64`-Zug); faellt sie, wird der GANZE Rest gemischt
/// (`SliceRandom::shuffle`, kein Deckel). Die Ausgabe ist per Konstruktion
/// eine Permutation der Eingabe und damit eine gueltige `return_order`
/// (`game.rs:244-256` prueft sie als Multiset).
pub(super) fn sample_random_return_order<R: Rng + ?Sized>(
    p: f64,
    order: &[usize],
    rng: &mut R,
) -> Option<Vec<usize>> {
    if !(p > 0.0) || order.len() < RETURN_ORDER_MIN_REST {
        return None;
    }
    if rng.random::<f64>() >= p {
        return None;
    }
    let mut shuffled = order.to_vec();
    shuffled.shuffle(rng);
    Some(shuffled)
}

/// Die Streuung als EIN Handgriff ueber dem Ergebnis von
/// [`choose_return_order`]: `order` kommt herein, die (eventuell) gestreute
/// Fassung geht hinaus, und die Nebenausgabe `randomized` wird NUR gesetzt,
/// wenn die Muenze gefallen ist.
///
/// Dass die Streuung NACH dem Entscheider sitzt und nicht in ihm, ist Absicht:
/// sie ist von `return_order_mode` unabhaengig und ueberschreibt jeden Modus
/// gleich. Bei `random = None` (jeder Aufrufer ausser der Erzeugung) und bei
/// `p = 0` passiert nichts -- derselbe Vec geht unveraendert hinaus.
///
/// OFFEN GELASSEN, weil par.11 dazu nichts sagt: ob die Streuung mit Modus 1/2
/// KOMBINIERT sinnvoll ist. Gebaut ist die allgemeine Form (sie ueberschreibt
/// jeden Modus); die Erzeugung faehrt Modus 0, dort stellt sich die Frage
/// nicht.
pub(super) fn apply_return_order_random(
    order: Vec<usize>,
    random: Option<ReturnOrderRandom<'_>>,
) -> Vec<usize> {
    let Some(r) = random else { return order };
    // Rundenfenster VOR dem RNG-Aufbau (par.11b): in Runde NUM_ROUNDS wird
    // weder gestreut noch gezogen noch markiert -- der Halbzug bleibt dort
    // bitidentisch zum Bestand, auch bei `p > 0`.
    if !return_order_round_allowed(r.round_number) {
        return order;
    }
    let mut rng = StdRng::seed_from_u64(r.seed);
    match sample_random_return_order(r.p, &order, &mut rng) {
        Some(shuffled) => {
            r.randomized.set(true);
            shuffled
        }
        None => order,
    }
}

/// Additive Record-Markierung der Streuung (par.11): `None` = kein Feld, der
/// Record ist dann byte-gleich zum Bestand. Eigener Schluessel neben
/// `start_slot_randomized`/`start_tile_randomized`, damit eine Sonde die
/// Streuquellen nicht verwechselt.
///
/// **`policy_target_valid` wird hier NICHT angefasst** -- der Unterschied zur
/// Startkuppel, siehe Modul-Kommentar oben Punkt 2.
pub(super) fn return_order_randomized_field(randomized: bool) -> Option<Value> {
    randomized.then(|| json!(true))
}
