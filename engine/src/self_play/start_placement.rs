//! Wahl der Startplatzierung: Kandidaten, Startslot, zufällige Starkplatte (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Heuristik-Wahl der Startkuppel für Spieler `pi` (Farb-Häufigkeit + Eckbonus):
/// liefert `(tile_id, slot_row, slot_col, rotation)`. `None`, wenn kein Display
/// oder kein freier Slot. Gemeinsam genutzt von Self-Play und Arena.
/// Alle bewerteten Startkuppel-Kandidaten `(score, tile_id, slot_r, slot_c,
/// rotation)` in fester Reihenfolge: Platte aussen, Slot in der Mitte,
/// Rotation zuinnerst. Herausgezogen, damit die Varianten-Fassung unten
/// dieselbe Bewertung benutzt statt sie nachzubilden.
// `pub(crate)` seit 2026-08-26: der Referee prueft eine EXTERN entschiedene
// Startsetzung gegen genau diese Kandidatenmenge. Reine
// Sichtbarkeits-Erweiterung.
pub(crate) fn start_placement_kandidaten(
    state: &GameState,
    pi: usize,
) -> Vec<(f64, usize, usize, usize, u32)> {
    let mut out = Vec::new();
    if state.dome_display.is_empty() {
        return out;
    }
    let empties = state.players[pi].dome_grid.empty_slots();
    if empties.is_empty() {
        return out;
    }
    let counts = sun_color_counts(state);
    for tile in &state.dome_display {
        for &(r, c) in &empties {
            let corner = if (r == 0 || r == 2) && (c == 0 || c == 2) { 0.5 } else { 0.0 };
            for &rot in &[0u32, 90, 180, 270] {
                let spaces = match tile.rotated_spaces(rot) {
                    Ok(s) => s,
                    Err(_) => continue,
                };
                let mut score = corner;
                for sp in &spaces {
                    score += match sp.space_type {
                        SpaceType::Normal => sp
                            .required_color
                            .and_then(color_index)
                            .map(|i| counts[i] as f64)
                            .unwrap_or(0.0),
                        SpaceType::Wild => *counts.iter().max().unwrap_or(&0) as f64,
                        SpaceType::Special => 0.0,
                    };
                }
                out.push((score, tile.tile_id, r, c, rot));
            }
        }
    }
    out
}

/// Slot-Index `row * 3 + col` des 3x3-Kuppelrasters (`board.rs::empty_slots`
/// laeuft `r` in 0..3 aussen, `c` in 0..3 innen) -> `(row, col)`.
///
/// REINE Funktion, absichtlich getrennt vom Env-Leser darunter: so laesst sich
/// die Umrechnung testen, ohne `std::env::set_var` gegen die parallel
/// laufenden Tests der Datei zu setzen.
pub(super) fn parse_start_slot(raw: &str) -> Option<(usize, usize)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    match trimmed.parse::<usize>() {
        Ok(v) if v < 9 => Some((v / 3, v % 3)),
        _ => None,
    }
}

/// Warn-Merker je Spieler: ein ungueltiger Knopfwert soll EINMAL melden, nicht
/// in jeder Partie eines Arena-Laufs.
static START_SLOT_WARNED: [std::sync::atomic::AtomicBool; 2] = [
    std::sync::atomic::AtomicBool::new(false),
    std::sync::atomic::AtomicBool::new(false),
];

/// Diagnose-Knopf `MOSAIC_START_SLOT_P0` / `..._P1`
/// (`PREREG_start_dome_choice.md` par.4, Stufe 0): erzwingt den SLOT der
/// Startkuppel fuer den jeweiligen Spieler. Platte und Rotation waehlt weiter
/// die Handregel, nur unter dieser Einschraenkung.
///
/// UNGESETZT = Bestand, bitidentisch. Ungueltige Werte -> einmalige Warnung
/// und Bestand. Duenne Huelle um [`parse_start_slot`]; gelesen wird JE
/// PARTIE (kein `OnceLock`), damit ein Treiber die neun Slots in EINEM Prozess
/// nacheinander fahren kann.
pub(super) fn forced_start_slot(pi: usize) -> Option<(usize, usize)> {
    if pi > 1 {
        return None;
    }
    // Zwei Literal-Aufrufe statt eines Namens in einer Variablen: der
    // Lesestellen-Scanner der Registratur (knob_registry.rs) erkennt nur
    // `env::var("MOSAIC_...")` mit dem Namen auf derselben Zeile.
    let (name, raw) = if pi == 0 {
        ("MOSAIC_START_SLOT_P0", std::env::var("MOSAIC_START_SLOT_P0").ok()?)
    } else {
        ("MOSAIC_START_SLOT_P1", std::env::var("MOSAIC_START_SLOT_P1").ok()?)
    };
    if raw.trim().is_empty() {
        return None;
    }
    match parse_start_slot(&raw) {
        Some(rc) => Some(rc),
        None => {
            if !START_SLOT_WARNED[pi].swap(true, std::sync::atomic::Ordering::Relaxed) {
                eprintln!(
                    "[start_slot] {name}={raw:?} ist kein Slot-Index 0..8 -- Knopf ignoriert, \
                     Bestandswahl bleibt."
                );
            }
            None
        }
    }
}

/// Gueltigkeitspruefung von `MOSAIC_START_SLOT_RANDOM_P` -- `None` = ungueltig.
/// Eigene reine Funktion (gleiches Muster wie `sanitize_deviate_prob` und
/// `sanitize_excursion_prob`), damit die Pruefung isoliert testbar bleibt: der
/// Getter darunter cached prozessweit (OnceLock).
pub(super) fn sanitize_start_slot_random_p(raw: f64) -> Option<f64> {
    (0.0..=1.0).contains(&raw).then_some(raw)
}

/// Erzeugungsknopf `MOSAIC_START_SLOT_RANDOM_P`
/// (`PREREG_start_dome_choice.md` par.9b, `PREREG_v29_window.md` par.6b):
/// Wahrscheinlichkeit JE PARTIE UND JE SPIELER, dass der Slot der Startkuppel
/// gleichverteilt aus den freien Slots gezogen wird statt von der Handregel zu
/// kommen. Zweck ist NICHT, einen besseren Slot zu lernen (Stufe 0 par.9: der
/// Bestandsslot ist der beste), sondern den Zustandsraum abzudecken, den ein
/// Gegner mit anderer Regel erzeugt.
///
/// Default `0.0` = AUS = byte-identisches Bestandsverhalten, und zwar im
/// starken Sinn: bei `0.0` wird KEINE einzige Zufallszahl gezogen (siehe
/// [`sample_random_start_slot`]s Fruehausstieg), der Zufallsstrom der Partie
/// verschiebt sich also nicht. Ausserhalb `[0,1]` -> Default mit EINMALIGER
/// Warnung (OnceLock).
pub(super) fn start_slot_random_p() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let raw = crate::net_mcts::read_f64_env("MOSAIC_START_SLOT_RANDOM_P", 0.0);
        sanitize_start_slot_random_p(raw).unwrap_or_else(|| {
            eprintln!(
                "⚠️  MOSAIC_START_SLOT_RANDOM_P={raw} liegt nicht in [0,1] -- Startslot-Streuung \
                 bleibt AUS (0.0)."
            );
            0.0
        })
    })
}

/// Kern der Startslot-Streuung als REINE Funktion: `p` und der RNG kommen von
/// aussen, damit der Test beide Enden ohne `std::env::set_var` fahren kann.
///
/// Vertrag (die Bitidentitaets-Bedingung des Knopfs): bei `p <= 0.0` oder
/// leerer Slotmenge wird VOR jeder Ziehung ausgestiegen -- kein `rng`-Griff,
/// der Strom der Partie bleibt Zug fuer Zug der alte. Erst bei `p > 0` faellt
/// die Muenze (ein `f64`-Zug), und nur wenn sie faellt, kommt der
/// gleichverteilte Index dazu (ein zweiter Zug).
pub(super) fn sample_random_start_slot<R: Rng + ?Sized>(
    p: f64,
    empties: &[(usize, usize)],
    rng: &mut R,
) -> Option<(usize, usize)> {
    if !(p > 0.0) || empties.is_empty() {
        return None;
    }
    if rng.random::<f64>() >= p {
        return None;
    }
    Some(empties[rng.random_range(0..empties.len())])
}

/// Reine Auswertung des Knopfwerts von `MOSAIC_START_TILE_RANDOM_P0/P1`:
/// `Some(true)` = streuen, `Some(false)` = Bestand, `None` = ungueltig.
///
/// Getrennt vom Env-Leser darunter aus demselben Grund wie
/// [`parse_start_slot`]: so laesst sich die Auswertung testen, ohne
/// `std::env::set_var` gegen die parallel laufenden Tests der Datei zu setzen.
pub(super) fn parse_start_tile_random(raw: &str) -> Option<bool> {
    match raw.trim().parse::<u8>() {
        Ok(0) => Some(false),
        Ok(1) => Some(true),
        _ => None,
    }
}

/// Warn-Merker je Spieler: ein ungueltiger Knopfwert soll EINMAL melden.
static START_TILE_RANDOM_WARNED: [std::sync::atomic::AtomicBool; 2] = [
    std::sync::atomic::AtomicBool::new(false),
    std::sync::atomic::AtomicBool::new(false),
];

/// Diagnose-Knopf `MOSAIC_START_TILE_RANDOM_P0` / `..._P1`
/// (`PREREG_start_dome_choice.md` par.9a Punkt 1): waehlt PLATTE und ROTATION
/// der Startkuppel gleichverteilt aus den Kandidaten des Slots, statt sie nach
/// Farbzaehlern zu bewerten. Der SLOT bleibt der, den die Handregel gewaehlt
/// haette (also (0,0), oder der erzwungene Slot aus `MOSAIC_START_SLOT_P0/P1`).
///
/// UNGESETZT = Bestand, bitidentisch: der Zweig wird gar nicht betreten, es
/// wird keine Zufallszahl gezogen. Ungueltige Werte -> einmalige Warnung und
/// Bestand. Gelesen wird JE STARTSETZUNG (kein `OnceLock`), damit ein Treiber
/// beide Arme in EINEM Prozess nacheinander fahren kann.
pub(super) fn random_start_tile_enabled(pi: usize) -> bool {
    if pi > 1 {
        return false;
    }
    // Zwei Literal-Aufrufe statt eines Namens in einer Variablen -- siehe
    // `forced_start_slot`: der Lesestellen-Scanner der Registratur erkennt nur
    // `env::var("MOSAIC_...")` mit dem Namen auf derselben Zeile.
    let (name, raw) = if pi == 0 {
        ("MOSAIC_START_TILE_RANDOM_P0", std::env::var("MOSAIC_START_TILE_RANDOM_P0"))
    } else {
        ("MOSAIC_START_TILE_RANDOM_P1", std::env::var("MOSAIC_START_TILE_RANDOM_P1"))
    };
    let Ok(raw) = raw else {
        return false;
    };
    if raw.trim().is_empty() {
        return false;
    }
    match parse_start_tile_random(&raw) {
        Some(v) => v,
        None => {
            if !START_TILE_RANDOM_WARNED[pi].swap(true, std::sync::atomic::Ordering::Relaxed) {
                eprintln!(
                    "[start_tile] {name}={raw:?} ist kein 0/1 -- Knopf ignoriert, \
                     Bestandswahl bleibt."
                );
            }
            false
        }
    }
}

/// Kern der Platten-/Rotations-Streuung als REINE Funktion: Kandidatenmenge,
/// Slot und RNG kommen von aussen, damit der Test ohne `std::env::set_var`
/// laeuft.
///
/// Gezogen wird GLEICHVERTEILT aus genau den Kandidaten dieses Slots (bis zu
/// 3 Platten x 4 Rotationen = 12). Die Bewertung `k.0` wird bewusst ignoriert
/// -- sie ist der Gegenstand der Messung, nicht ihr Werkzeug. Leere Auswahl ->
/// `None` und KEIN rng-Griff.
pub(super) fn sample_random_start_tile<R: Rng + ?Sized>(
    candidates: &[(f64, usize, usize, usize, u32)],
    slot: (usize, usize),
    rng: &mut R,
) -> Option<(usize, usize, usize, u32)> {
    let in_slot: Vec<&(f64, usize, usize, usize, u32)> = candidates
        .iter()
        .filter(|k| k.2 == slot.0 && k.3 == slot.1)
        .collect();
    if in_slot.is_empty() {
        return None;
    }
    let pick = in_slot[rng.random_range(0..in_slot.len())];
    Some((pick.1, pick.2, pick.3, pick.4))
}

pub(crate) fn choose_start_placement(state: &GameState, pi: usize) -> Option<(usize, usize, usize, u32)> {
    choose_start_placement_rng(state, pi, None::<&mut StdRng>)
}

/// Wie [`choose_start_placement`], aber mit optionalem Partie-RNG.
///
/// `rng = None` ist der Bestand und der Default aller Aufrufer, die den
/// Diagnoseknopf nicht sehen sollen (Referee, Rundenuebergang, `py.rs`). Nur
/// wo ein RNG durchgereicht wird UND `MOSAIC_START_TILE_RANDOM_P0/P1` gesetzt
/// ist, wird Platte und Rotation gestreut -- der Slot bleibt der der
/// Handregel, denn `base` ist deren Wahl (samt ihres Rueckfalls bei belegtem
/// erzwungenem Slot).
pub(crate) fn choose_start_placement_rng<R: Rng + ?Sized>(
    state: &GameState,
    pi: usize,
    rng: Option<&mut R>,
) -> Option<(usize, usize, usize, u32)> {
    let forced = forced_start_slot(pi);
    let base = choose_start_placement_with_slot(state, pi, forced)?;
    match rng {
        // Der Knopf wird NUR gelesen, wenn ueberhaupt ein RNG da ist; bei
        // ungesetztem Knopf faellt kein Zug und die Rueckgabe ist `base`,
        // also Ausdruck fuer Ausdruck der Bestand.
        Some(r) if random_start_tile_enabled(pi) => {
            let candidates = start_placement_kandidaten(state, pi);
            Some(sample_random_start_tile(&candidates, (base.1, base.2), r).unwrap_or(base))
        }
        _ => Some(base),
    }
}

/// Kern der Startkuppel-Wahl. `forced_slot = None` ist der Bestand.
///
/// Mit erzwungenem Slot bleibt die BEWERTUNG dieselbe -- gewaehlt wird das
/// beste `(Platte, Rotation)` unter den Kandidaten dieses Slots. Ist der Slot
/// nicht frei (dann liefert `start_placement_kandidaten` fuer ihn nichts),
/// faellt die Wahl auf den Bestand zurueck, statt die Partie abzubrechen.
pub(crate) fn choose_start_placement_with_slot(
    state: &GameState,
    pi: usize,
    forced_slot: Option<(usize, usize)>,
) -> Option<(usize, usize, usize, u32)> {
    // Strikt groesser und feste Reihenfolge -- bei Gleichstand gewinnt der
    // ZUERST gepruefte Kandidat. Byte-identisch zum Bestand, das ist der
    // Elo-Anker.
    let mut best: Option<(f64, usize, usize, usize, u32)> = None;
    for k in start_placement_kandidaten(state, pi) {
        if let Some((fr, fc)) = forced_slot {
            if k.2 != fr || k.3 != fc {
                continue;
            }
        }
        if best.map_or(true, |(b, ..)| k.0 > b) {
            best = Some(k);
        }
    }
    if best.is_none() && forced_slot.is_some() {
        return choose_start_placement_with_slot(state, pi, None);
    }
    best.map(|(_, t, r, c, rot)| (t, r, c, rot))
}

/// Wie [`choose_start_placement`], aber fuer `hv3` mit gestreuter ECKE.
///
/// **Warum:** der Bestandspfad vergleicht mit striktem `>` in fester
/// Reihenfolge, und der Eck-Bonus ist fuer alle vier Ecken derselbe `0.5` --
/// Gleichstaende sind damit der Normalfall und werden systematisch nach oben
/// links aufgeloest. Gemessen 2026-08-24: 28 von 35 vollen Spalten lagen links
/// (S0 16, S1 12, S5 1). Fuer ein Lehr-Korpus ist das die falsche Art
/// Determinismus; das Netz lernte "Spalten baut man links".
///
/// **Was gestreut wird:** die ECKE, per Partie-Seed. Innerhalb der gewaehlten
/// Ecke entscheidet danach unveraendert die Bewertung ueber Platte und
/// Rotation -- die Streuung wechselt also die Seite, nicht die Qualitaet der
/// Wahl. Gibt es dort keinen Kandidaten, faellt sie auf den Bestandspfad
/// zurueck.
///
/// **Anker unberuehrt:** `Hv1` delegiert Ausdruck fuer Ausdruck. Der Seed kommt
/// als Parameter statt aus einer Thread-lokalen Zelle -- `choose_start_placement`
/// ist geteilter Code, und ein prozess- oder threadweiter Zustand waere in einer
/// Partie hv1 GEGEN hv3 genau die Fehlerquelle, vor der die Kampagne mehrfach
/// stand.
pub(crate) fn choose_start_placement_with_variant(
    state: &GameState,
    pi: usize,
    variant: crate::mcts::HeuristicVariant,
    game_seed: u64,
) -> Option<(usize, usize, usize, u32)> {
    if !variant.is_hv3() {
        return choose_start_placement(state, pi);
    }
    let all = start_placement_kandidaten(state, pi);
    if all.is_empty() {
        return None;
    }
    // Seed je Partie UND Spieler -- sonst waehlen beide Seiten dieselbe Ecke
    // und die Spiegelung faende wieder nicht statt.
    const CORNERS: [(usize, usize); 4] = [(0, 0), (0, 2), (2, 0), (2, 2)];
    let pick = (game_seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(pi as u64 + 1)
        >> 17) as usize
        % CORNERS.len();
    let (want_r, want_c) = CORNERS[pick];
    let best_in_corner = all
        .iter()
        .filter(|k| k.2 == want_r && k.3 == want_c)
        .fold(None::<&(f64, usize, usize, usize, u32)>, |acc, k| match acc {
            Some(b) if b.0 >= k.0 => Some(b),
            _ => Some(k),
        });
    match best_in_corner {
        Some(&(_, t, r, c, rot)) => Some((t, r, c, rot)),
        None => choose_start_placement(state, pi),
    }
}

// ── Einzelschritte ────────────────────────────────────────────────────────────
