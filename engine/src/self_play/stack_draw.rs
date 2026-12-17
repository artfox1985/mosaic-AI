//! Auflösung der Stapelziehung und Anwenden der gewählten Aktion (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Beste erreichbare Bewertung einer (schon gezogenen) Platte über alle
/// freien Slots × Rotationen: Wertungsplatten-Fortschritt + eigene
/// Bonuspunkte (werden später beim Füllen des Spezialfelds real ausgezahlt)
/// + Wild-Spaces (akzeptieren jede Farbe → Flexibilität, unabhängig davon
/// welche Farbe der Spieler noch braucht). OHNE Punktkosten -- die werden
/// separat als Gesamtzahl gezogener Karten geführt, nicht pro Kandidat.
/// Gibt (Score, slot_row, slot_col, rotation) zurück.
fn best_eval_for_tile(state: &GameState, tile: &crate::dome::DomeTile) -> (f64, usize, usize, u32) {
    let pi = state.current_player;
    let mut best = (f64::NEG_INFINITY, 0usize, 0usize, 0u32);
    for (sr, sc) in state.players[pi].dome_grid.empty_slots() {
        for &rotation in &[0u32, 90, 180, 270] {
            let mut g = Game { state: state.clone() };
            g.state.pending_stack_draw = vec![tile.clone()];
            // Nur diese eine Platte ist "gezogen" -- kein Rest, return_order
            // bleibt leer (triviale einzige gueltige Reihenfolge).
            let mv = DrawFromStackMove {
                chosen_id: tile.tile_id,
                slot_row: sr,
                slot_col: sc,
                rotation,
                return_order: Vec::new(),
            };
            if execute_draw_from_stack(&mut g.state, &mv).is_ok() {
                let progress = scoring_progress(&g.state.players[pi], &g.state.scoring_tile_ids);
                let placed = g.state.players[pi].dome_grid.dome_slots[sr][sc].as_ref();
                let bonus = placed.map_or(0, |t| t.bonus_points) as f64;
                let wild_count = placed.map_or(0, |t| {
                    t.spaces.iter().filter(|s| s.space_type == SpaceType::Wild).count()
                }) as f64;
                let score = progress + bonus + wild_count;
                if score > best.0 {
                    best = (score, sr, sc, rotation);
                }
            }
        }
    }
    best
}

/// Durchschnittlicher TYP-Basiswert (Bonus + Wild-Anzahl) über den echten
/// Rest-Stapel -- das ist alles, was die Rückseite vor dem nächsten Zug
/// verrät (keine Farbanordnung).
fn avg_remaining_type_value(state: &GameState) -> f64 {
    if state.dome_tile_pool.is_empty() {
        return f64::NEG_INFINITY;
    }
    let sum: f64 = state
        .dome_tile_pool
        .iter()
        .map(|t| {
            t.bonus_points as f64
                + t.spaces.iter().filter(|s| s.space_type == SpaceType::Wild).count() as f64
        })
        .sum();
    sum / state.dome_tile_pool.len() as f64
}

// ── Rueckgabe-Reihenfolge der Kuppelplatten ──────────────────────────────────
//
// `PREREG_dome_return_order.md` par.1/par.4. Wer beim verdeckten Ziehen
// mehrere Kuppelplatten zieht, behaelt eine und legt die uebrigen in
// BELIEBIGER Reihenfolge unter den Stapel zurueck -- ein legaler Freiheitsgrad,
// den der Bestand nicht nutzt (kanonisch die Ziehreihenfolge).
//
// WELCHE POSITION VON `return_order` LIEGT OBEN? Die ERSTE. Belegt am Code,
// nicht hergeleitet:
//   * gezogen wird vom KOPF des Vec: `state.dome_tile_pool.remove(0)`
//     (game.rs:187, `execute_draw_stack_peek`) -- Index 0 ist also "oben";
//   * zurueckgelegt wird ans ENDE: `state.dome_tile_pool.push(t)` in der
//     Schleife `for id in &m.return_order` (game.rs:290-295,
//     `execute_draw_from_stack`) -- der Block landet ganz UNTEN, und INNERHALB
//     des Blocks bekommt `return_order[0]` den kleinsten Index;
//   * derselbe Block wird von `state.rs::note_dome_pool_return` als EIN
//     `KnownPoolBlock` am Vec-Ende vermerkt, und
//     `state.rs::determinize_dome_pool` laesst ihn fuer seinen Rueckleger
//     UNVERAENDERT -- die gewaehlte Reihenfolge ueberlebt also in dessen
//     eigener Suche (Variante A).
// Folge: `return_order[0]` kommt von den zurueckgelegten Platten als ERSTE
// wieder ans Tageslicht. "Beste Platte nach oben" heisst darum: beste Platte
// an Position 0, NICHT zuletzt zurueckgelegt.

/// Führt einen kompletten Stapel-Zug (Aktion A) aus: mind. 1 Pflichtzug,
/// danach per Ein-Schritt-Erwartungswert-Vergleich weiterziehen oder
/// aufhören, abschließend die beste gezogene Platte in den besten Slot legen.
/// Mehrere echte `apply_drafting`-Aufrufe -- der Zug ist erst danach beendet
/// (switch_player passiert im letzten `DrawStack`-Aufruf).
///
/// Bestandsaufrufer: Rueckgabe in Ziehreihenfolge, kein Netz
/// (`return_order_mode = 0`) -- bitidentisch. Wer den Knopf aus
/// `PREREG_dome_return_order.md` par.4 verdrahten will, nimmt
/// [`resolve_and_apply_stack_draw_with`].
// Ohne Aufrufer, seit der Knopf `MOSAIC_RETURN_ORDER_MODE` alle Pfade auf
// `resolve_and_apply_stack_draw_with` gelegt hat. Sie bleibt als benannter
// Einstieg stehen, weil die Registratur und drei Modulkommentare sie
// namentlich fuehren (`knob_registry.rs` Z.156, `referee.rs` Z.430,
// `py.rs` Z.1039, `net_mcts.rs` Z.658) -- ein Loeschen liesse diese
// Verweise ins Leere zeigen und ist ein eigener Entscheid, keine
// Aufraeumarbeit im Vorbeigehen.
#[allow(dead_code)]
pub(super) fn resolve_and_apply_stack_draw(game: &mut Game) -> Result<Action, String> {
    resolve_and_apply_stack_draw_with(game, None, 0, None)
}

/// Wie [`resolve_and_apply_stack_draw`], zusaetzlich mit dem Netz DIESER
/// SEITE und ihrem `return_order_mode` (`PREREG_dome_return_order.md` par.4).
/// `net` wird ausschliesslich in Modus 1 gelesen; bei Modus 0 ist der Ablauf
/// byte-identisch zum Bestand (kein Klon, kein Vorwaertspass, keine
/// Zufallszahl).
///
/// `random` ist die ERZEUGUNGS-Streuung aus par.11 (siehe
/// [`ReturnOrderRandom`]): `None` bei jedem Aufrufer ausser dem
/// aufzeichnenden Zweig von [`unified_game_loop`], und auch dort nur, wenn
/// `MOSAIC_RETURN_ORDER_RANDOM_P > 0` ist.
pub(super) fn resolve_and_apply_stack_draw_with(
    game: &mut Game,
    net: Option<&Net>,
    return_order_mode: u8,
    random: Option<ReturnOrderRandom<'_>>,
) -> Result<Action, String> {
    game.apply_drafting(&Action::DrawStackPeek)?;
    // Terminierung: `can_draw_stack_peek` wird false, sobald
    // `state.dome_tile_pool` leer ist (`validate_draw_stack_peek`,
    // game.rs) -- jeder Redraw entnimmt per `dome_tile_pool.remove(0)`
    // GENAU eine Platte (execute_draw_stack_peek), der Pool schrumpft also
    // strikt monoton und ist von Haus aus endlich (<= 18 Platten). Die
    // Schleife terminiert daher beweisbar von selbst, auch seit R6 die
    // punktbasierte Budget-Schranke entfernt hat (Regelbuch-Audit
    // 2026-07-21: Weiterziehen darf jetzt beliebig oft wiederholt werden).
    // Deckel unten ist reine Gürtel+Hosenträger-Absicherung (Nacht-Hänger
    // 2026-07-22 hat gezeigt, dass "beweisbar endlich" allein keine
    // ausreichende Grundlage mehr ist, siehe fill_large_factory-Fix in
    // state.rs) -- sollte in der Praxis nie greifen.
    const MAX_STACK_PEEKS: u32 = 20;
    let mut peeks: u32 = 0;
    loop {
        let cost_so_far = game.state.pending_stack_draw.len() as f64;
        let stop_value = game
            .state
            .pending_stack_draw
            .iter()
            .map(|t| best_eval_for_tile(&game.state, t).0)
            .fold(f64::NEG_INFINITY, f64::max)
            - cost_so_far;
        if !crate::game::can_draw_stack_peek(&game.state) || peeks >= MAX_STACK_PEEKS {
            break;
        }
        if stack_draw_reservation() {
            // REPARIERTE FASSUNG (STATUS.md "Reparatur der Blindzieh-Stopp-Regel",
            // PREREG_stack_draw_reservation_rule.md par.5b). Der Bestand
            // vergleicht `avg_remaining_type_value` (Typmittelwert in [1,3])
            // gegen `best_eval_for_tile` (absolutes Brettniveau, mit
            // Kriterium 6 stark negativ) -- zwei Einheiten in einem Vergleich.
            // Hier stattdessen beide Seiten mit DERSELBEN Funktion und die
            // erwartete VERBESSERUNG statt des Niveaus:
            //     weiterziehen, solange E[max(V_next − V_hand, 0)] > 1 Punkt
            // Erwartungswert nur ueber die Pool-Platten des Typs, den die
            // sichtbare Rueckseite ansagt (`dome_tile_pool.first()`,
            // serialize.rs:270 -- das Signal ist gratis und wurde bisher
            // nicht genutzt).
            let v_hand = stop_value + cost_so_far; // versunkene Kosten heraus
            let Some(top) = game.state.dome_tile_pool.first() else { break };
            let typ = top.is_special_type();
            let mut summe = 0.0f64;
            let mut n = 0usize;
            for t in game.state.dome_tile_pool.iter().filter(|t| t.is_special_type() == typ) {
                summe += (best_eval_for_tile(&game.state, t).0 - v_hand).max(0.0);
                n += 1;
            }
            if n == 0 || summe / n as f64 <= 1.0 {
                break;
            }
        } else {
            let continue_estimate = avg_remaining_type_value(&game.state) - (cost_so_far + 1.0);
            if continue_estimate <= stop_value {
                break;
            }
        }
        game.apply_drafting(&Action::DrawStackPeek)?;
        peeks += 1;
    }

    let (chosen_id, sr, sc, rotation) = game
        .state
        .pending_stack_draw
        .iter()
        .map(|t| {
            let (score, sr, sc, rot) = best_eval_for_tile(&game.state, t);
            (score, t.tile_id, sr, sc, rot)
        })
        .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(_, id, sr, sc, rot)| (id, sr, sc, rot))
        .expect("pending_stack_draw darf hier nicht leer sein (mind. 1 Pflichtzug oben)");
    // Reihenfolge der Restplatten: bei `return_order_mode == 0` kanonisch die
    // Ziehreihenfolge wie beim Suchbaum-Pfad
    // (game.rs::generate_draw_stack_moves) -- keine gelernte Policy-Dimension
    // (wie moon_order/num_drawn). Modus 1/2 waehlen sie stattdessen am ENDE
    // der Ziehserie (PREREG_dome_return_order.md par.4); der Suchbaum bleibt
    // unveraendert.
    let mut return_order =
        choose_return_order(&game.state, chosen_id, sr, sc, rotation, return_order_mode, net);
    // par.11: die ERZEUGUNGS-Streuung sitzt NACH dem Entscheider und
    // ueberschreibt sein Ergebnis mit Wahrscheinlichkeit `p` durch eine
    // gleichverteilte Permutation DESSELBEN Multisets (also weiter eine
    // gueltige `return_order`). Der ganze Block bleibt bei `random == None`
    // -- jedem Aufrufer ausser der Erzeugung -- unbetreten: keine
    // Zufallszahl, nicht einmal der Klon fuer den Vergleich.
    if random.is_some() {
        let before = return_order.clone();
        return_order = apply_return_order_random(return_order, random);
        if return_order != before {
            // Zweite Diagnostik-Zeile neben der von par.5 unten, NUR bei
            // tatsaechlich veraenderter Reihenfolge. `before` ist das Ergebnis
            // des Entscheiders (bei Modus 0 die Ziehreihenfolge), `after` das
            // Gestreute; Schluessel englisch wie `drawn=`/`chosen=` in der
            // Zeile darunter, damit ein Parser beide gleich liest. Die
            // Record-Markierung haengt dagegen an der gefallenen Muenze, nicht
            // an der Abweichung -- siehe `ReturnOrderRandom::randomized`.
            game.state.log_event(format!(
                "[return_order] random before={before:?} after={return_order:?}"
            ));
        }
    }
    // Diagnostik fuer par.5 (Grundmenge: Rueckgaben mit >= 2 Restplatten,
    // Einheit: Rueckgaben), nur bei tatsaechlicher ABWEICHUNG. Der ganze
    // Block bleibt bei Modus 0 unbetreten -- dort ist `return_order` per
    // Konstruktion die Ziehreihenfolge, und der Vergleich wuerde nur eine
    // zweite Liste bauen, die der Bestand nie gebaut hat.
    if return_order_mode != 0 {
        let drawn_order: Vec<usize> = game
            .state
            .pending_stack_draw
            .iter()
            .filter(|t| t.tile_id != chosen_id)
            .map(|t| t.tile_id)
            .collect();
        if return_order != drawn_order {
            game.state.log_event(format!(
                "[return_order] mode={return_order_mode} drawn={drawn_order:?} chosen={return_order:?}"
            ));
        }
    }
    // Baustein B: zwei echte `apply_drafting`-Aufrufe (Stufe 1 Slot, Stufe 2
    // Rotation) statt eines einzelnen `DrawStack` -- die zurückgegebene
    // Aktion ist die Stufe-1-Wahl (traegt chosen_id/slot_row/slot_col, wie
    // von den Aufrufern/Tests unten gelesen), die Rotation ist zu diesem
    // Zeitpunkt bereits angewendet.
    // R3-RUECKFALL (`PREREG_dome_return_order.md` par.12.1/12.7/12.9). Seit dem
    // Nutzer-Entscheid 2026-09-18 ("dann a") erreicht dieser Aufloeser eine
    // Seite mit aktivem Tor GAR NICHT MEHR: `apply_chosen_action_with`
    // schickt sie ueber die Schleife, die den Rueckgabeknoten als eigenen
    // Entscheid mit Besuchsverteilung spielt. Umgekehrt oeffnet
    // `apply_drafting` den Knoten nur bei aktivem Tor -- der folgende Block ist
    // ueber `apply_chosen_action_with` also unerreichbar und stand am
    // 2026-09-18 nur noch fuer direkte Aufrufer des Aufloesers
    // (`resolve_and_apply_stack_draw`, Tests). Er BLEIBT als Absicherung:
    // schliesst den Knoten mit genau der Wahl des Entscheiders oben
    // (`choose_return_order`), Endzustand identisch zum Weg ohne Knoten.
    // Loeschen ist ein eigener Entscheid, keine Aufraeumarbeit im Vorbeigehen.
    let return_head = return_order.first().copied();
    let mv = DrawFromStackMove { chosen_id, slot_row: sr, slot_col: sc, rotation: 0, return_order };
    let final_action = Action::ChooseDrawStackSlot(mv);
    // K2: erreicht dieser Aufloeser eine Seite mit Tor (direkte Aufrufer, die
    // Schleife schickt solche Seiten nicht hierher), hoert er vor der Wahl auf.
    // Bei Tor aus ist `can_stop_draw_stack` false und der Ablauf der Bestand.
    if crate::game::can_stop_draw_stack(&game.state) {
        game.apply_drafting(&Action::StopDrawStack)?;
    }
    game.apply_drafting(&final_action)?;
    if let Some(pending) = game.state.pending_return_order.clone() {
        // Position des vom Entscheider gewaehlten Kopfes in der
        // Ziehreihenfolge. Modus 0 waehlt Position 0, Modus 1 permutiert genau
        // den gedeckelten Kopf (`RETURN_ORDER_MAX_PERMUTED`) und ist damit immer
        // ausdrueckbar; Modus 2 (Handregel ohne Netz, Diagnoseknopf) koennte
        // theoretisch eine Platte JENSEITS des Deckels nach vorne ziehen -- dann
        // bleibt es bei Position 0, dem kanonischen Kopf. Kein stiller
        // Zustandsschaden: jede Position ergibt eine gueltige Reihenfolge.
        let cand = crate::game::return_first_candidates(&pending);
        let pos = return_head
            .and_then(|id| pending.rest_in_draw_order.iter().position(|&x| x == id))
            .filter(|p| cand.contains(p))
            .unwrap_or(0);
        game.apply_drafting(&Action::ChooseReturnFirst(pos))?;
    }
    game.apply_drafting(&Action::ChooseDomeRotation(rotation))?;
    Ok(final_action)
}

/// Wendet eine gewählte Drafting-Aktion an. Bei `Action::DrawStackPeek`
/// (Start eines Stapel-Zugs) übernimmt `resolve_and_apply_stack_draw` das
/// komplette Peek-Entscheiden-Wählen-Prozedere (mehrere echte
/// `apply_drafting`-Aufrufe) -- der Aufrufer sieht danach den fertig
/// abgeschlossenen Zustand (Zug beendet). Alle anderen Aktionen einmalig
/// normal angewendet. Gibt bei Erfolg die TATSÄCHLICH final ausgeführte
/// Aktion zurück (bei DrawStackPeek also das konkrete `DrawStack`, nicht den
/// Peek selbst) -- für Aufrufer, die den echten Zug anzeigen/loggen müssen.
/// Zentraler Einhängepunkt für jede Stelle, die eine gewählte Drafting-Aktion
/// tatsächlich ausführt.
///
/// Gibt `Err` weiter, statt es zu verschlucken: `a` stammt zwar immer aus
/// `drafting_actions()` (also zum Zeitpunkt der Wahl "legal"), aber bei
/// zweistufigen Zügen (Kuppel/Stapel-Rotation) kann sich der Rundenzustand
/// zwischen Stufe 1 und Stufe 2 durch einen Engine-Bug ändern (siehe
/// `validate_draw_from_stack`-Kommentar zur Kuppel-Rundenkappe) -- ein
/// stilles `let _ =` würde dem Aufrufer dann `applied: true` für einen nie
/// angewendeten Zug vortäuschen und Server-/Trainingszustand entsynchronisieren.
/// `MOSAIC_STACK_DRAW_RESEARCH` (2026-08-10, Nutzer-Auftrag): schaltet die
/// Sammelauflösung des Stapelzugs ab. Default `false` = bit-identisches
/// Bestandsverhalten.
///
/// WARUM: die Suche ZERLEGT den Stapelzug bereits -- `DrawStackPeek` wird in
/// der Expansion über `apply_drafting` angewandt, und die Folgeentscheidungen
/// sind eigene Aktionen mit eigenen Kindern (`ChooseDrawStackSlot`,
/// `ChooseDomeRotation`, siehe `net_mcts.rs`-Kommentare). Die Wurzelaktion
/// `DrawStackPeek` ist EIN Peek -- genau das, was das Netz sanktioniert hat.
/// `resolve_and_apply_stack_draw` zieht danach in eigener Schleife bis zu
/// 20-mal weiter (je −1 Pkt) und wählt Platte, Slot und Rotation selbst. Die
/// Suche hat damit eine Fortsetzung bewertet, die nicht ausgeführt wird --
/// KOSTEN und ERGEBNIS weichen beide vom Bewerteten ab, und dadurch ist auch
/// der Vergleich der Wurzelaktion "Ziehen" gegen die anderen Wurzelzüge auf
/// falscher Grundlage getroffen.
///
/// Mit Knopf AN wird nur der eine Peek angewandt; der Aufrufer sucht danach
/// neu (die Aufruf-Schleifen tun das ohnehin je Aktion, und bei nicht-leerem
/// `pending_stack_draw` sind laut `game.rs` NUR Stapel-Folgeaktionen legal).
/// Nebeneffekt, bewusst: die −1 Pkt stehen dann schon im Score, wenn die
/// nächste Suche läuft -- das Netz sieht die Kosten in seinen eigenen Köpfen,
/// statt dass `best_eval_for_tile` sie per `cost_so_far` von Hand gegenrechnet.
/// Reparierte Blindzieh-Stopp-Regel (`PREREG_stack_draw_reservation_rule.md`
/// par.5b). Default AUS = bit-identisches Bestandsverhalten; `=1` schaltet die
/// einheitentreue Fassung scharf. Als Knopf und nicht als Ersatz, damit die
/// Arena beide Arme fahren kann -- der Bestand ist der Elo-Bezug.
pub(crate) fn stack_draw_reservation() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        std::env::var("MOSAIC_STACK_DRAW_RESERVATION")
            .map(|v| !v.is_empty() && v != "0")
            .unwrap_or(false)
    })
}

pub(crate) fn stack_draw_research() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        std::env::var("MOSAIC_STACK_DRAW_RESEARCH")
            .map(|v| !v.is_empty() && v != "0")
            .unwrap_or(false)
    })
}

pub(crate) fn apply_chosen_action(game: &mut Game, a: Action) -> Result<Action, String> {
    apply_chosen_action_with(game, a, None, 0, None)
}

/// Wie [`apply_chosen_action`], zusaetzlich mit dem Netz DIESER SEITE und
/// ihrem `return_order_mode` (`PREREG_dome_return_order.md` par.4). Beides
/// wird ausschliesslich in der Stapelzug-Aufloesung gelesen; `(None, 0)` ist
/// byte-identisch zum Bestand, und genau das setzt
/// [`apply_chosen_action`] fuer jeden Aufrufer, der den Knopf nicht traegt.
///
/// VERDRAHTET ist der Knopf an drei Stellen -- `unified_game_loop`
/// (`PlayerLoopConfig::return_order_mode`, also Netz-Self-Play und beide
/// Netz-Arenen), `referee.rs::drafting_decide_and_apply_inprocess` und
/// `py.rs::ai_drafting_net_step`. NICHT verdrahtet ist der Worker-Pfad des
/// Referees (`drafting_apply_external`): dort liegt kein Netz im Prozess, die
/// Aktion kommt fertig von aussen.
///
/// `random` ist die ERZEUGUNGS-Streuung der Rueckgabe-Reihenfolge (par.11,
/// [`ReturnOrderRandom`]) und steht NUR im aufzeichnenden Zweig von
/// `unified_game_loop` auf `Some`. Referee und `py.rs` geben `None` -- ein
/// Erzeugungsknopf darf Arena, Gating und GUI nicht bewegen, dieselbe
/// Abgrenzung wie bei `MOSAIC_START_SLOT_RANDOM_P`.
///
/// **ZWEITES Tor neben dem Knopf (Nutzer-Entscheid 2026-09-18 "dann a",
/// `PREREG_dome_return_order.md` par.12.9):** spielt die Seite am Zug mit den
/// zusaetzlichen Entscheidungsknoten
/// ([`crate::game::stack_move_decided_by_loop`]), uebernimmt die SCHLEIFE den
/// Stapelzug -- hier wird dann nur der eine Peek angewandt, und die naechste
/// Runde der Schleife entscheidet `ChooseDrawStackSlot`, den Rueckgabeknoten und
/// `ChooseDomeRotation` je mit eigener Suche, eigener Besuchsverteilung und
/// eigenem Record. Wirkung wie [`stack_draw_research`], aber je SEITE und an
/// die Policy-Breite des Netzes gebunden statt an eine Umgebungsvariable.
/// Steht das Tor aus, ist die Zeile unveraendert der Bestand: derselbe
/// Aufloeser-Aufruf, kein zusaetzlicher Lesevorgang im heissen Pfad ausser
/// einem Bool-Zugriff.
///
/// Zwei Folgen, beide in par.12.9 registriert: `return_order_mode` (Modus 1/2)
/// und die Erzeugungs-Streuung `random` wirken bei aktivem Tor NICHT mehr, weil
/// beide ausschliesslich im Aufloeser sitzen -- an ihre Stelle tritt der
/// Rueckgabeknoten selbst. Unter `MOSAIC_STACK_DRAW_RESEARCH=1` (v29- und
/// v30-Erzeugung) gilt das schon heute fuer JEDE Seite.
pub(crate) fn apply_chosen_action_with(
    game: &mut Game,
    a: Action,
    net: Option<&Net>,
    return_order_mode: u8,
    random: Option<ReturnOrderRandom<'_>>,
) -> Result<Action, String> {
    match a {
        Action::DrawStackPeek
            if !stack_draw_research() && !crate::game::stack_move_decided_by_loop(&game.state) =>
        {
            resolve_and_apply_stack_draw_with(game, net, return_order_mode, random)
        }
        other => {
            game.apply_drafting(&other)?;
            Ok(other)
        }
    }
}

// ── Moon-Order-Target (Port von self_play.py:194-240) ─────────────────────────
