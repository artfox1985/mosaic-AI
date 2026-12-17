//! Bauer-Vorzug, Zustands-Fixup und asymmetrische Vorzugsseite (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Bauer-Vorzugskette (Provokation/Spaltenbau/Plattenbauer) -- die EINE
/// kanonische Reihenfolge fuer alle Vorzugs-Stellen. Bei unbesetzten
/// Knoepfen (`MOSAIC_SPALTENBAU`/`MOSAIC_PLATTENBAU` unset) liefern alle
/// drei Glieder `None` (dokumentiertes No-Op-Verhalten der Module selbst).
pub(crate) fn builder_drafting_preference(state: &GameState) -> Option<Action> {
    crate::provocation::preference_move(state)
        .or_else(|| crate::plate_builder::drafting_preference(state))
        .or_else(|| crate::plate_builder::dome_preference(state))
}

/// Nach-Korrektur fuer Seeding-Startzustaende (PREREG_start_position_seeding
/// par.3, Befund 2026-08-22): `json_to_state` rekonstruiert
/// `dome_tiles_placed_this_round` aus dem abgeleiteten `can_place_dome`-Bool
/// als 0 oder 2 -- bei einer bereits gelegten Kuppel (echter Zaehler 1)
/// UNTERTREIBT das, der geseedete Spieler darf eine Kuppel zu viel beginnen
/// und `execute_dome_move` reisst dann am Token-Verbrauch
/// (`use_player_token`, board.rs:366). Fix BEWUSST nur hier und nicht in
/// `json_to_state`: an dessen Bestandsverhalten haengen Paritaetssonde und
/// Frozen-Set-Messungen (Basislinien-Schutz). Wiederhergestellt wird die
/// Engine-Selbstspiel-Invariante tokens == gelegte Kuppeln (Peeks kommen im
/// Netz-Selbstspiel praktisch nicht vor, Review-Befund 3: 0 Peeks in 56
/// Partien; falls doch, ist die Korrektur konservativ-legal, nie zu locker).
///
/// ZWEITER Aufrufer (Kernbeweis-Diagnose, PREREG_agent_encapsulation.md
/// par.8e-Folge, 2026-08-24, empirisch belegt): `serialize::json_to_state_exact`
/// hat GENAU dieselbe Untertreibungs-Luecke -- an einer mitten in der
/// Stufe-2-Rotationswahl eingefrorenen Stellung (seed 910002, Runde 2,
/// Kachel 4 -> Slot (2,1), zweite Kuppel dieser Runde, tokens_used=1)
/// rekonstruiert sie `dome_tiles_placed_this_round=0` statt 1 -- die dadurch
/// im Suchbaum ILLEGAL verfuegbare dritte Kuppel-Platzierung derselben Runde
/// (dokumentierte Naeherungsgrenze, serialize.rs:597-606 Kategorie 3, "hoechstens
/// 1 Platzierung zu grosszuegig tiefer im Suchbaum") kippt die Rotationswahl
/// messbar (Rotation 90 statt 0 im WORKER-Pfad, waehrend der In-Process-Pfad
/// mit der korrekten Zwischenzahl 0 waehlt -- Kontrollexperiment: identischer
/// Zustand+Suchseed, NUR dieses eine Feld auf den `tokens_used`-abgeleiteten
/// Wert gepatcht, kippt `net_search_drafting_action` zurueck auf Rotation 0).
/// `pub(crate)` dafuer noetig (vorher modul-privat).
pub(crate) fn seed_state_fixup(st: &mut GameState) {
    for p in st.players.iter_mut() {
        if p.dome_tiles_placed_this_round == 0 {
            p.dome_tiles_placed_this_round =
                p.player_tokens_used.min(crate::board::DOME_TILES_PER_ROUND);
        }
    }
}

/// `MOSAIC_ASYM_VORZUG` -- Baustein 1, `PREREG_asymmetric_curriculum.md` par.3
/// (Arm S, "asymmetrisches Self-Play"). Default **0/aus** = Bestandsverhalten:
/// `play_net_self_play_game` gibt weiterhin BEIDEN Seiten `preference: true`
/// (par.2, `players: [player, player]`). Gesetzt (nicht leer und `!= "0"`,
/// gleiches Muster wie `stack_draw_research`): je Partie bekommt GENAU EINE
/// Seite den Bauer-Vorzug (`preference: true`), die andere `preference: false` --
/// Seitenwahl deterministisch aus dem Partie-Seed, siehe
/// [`asym_preference_side`]. `dome_preference` faehrt in derselben Kette mit
/// (par.4(1): NICHT getrennt schaltbar, das ist Absicht).
pub(super) fn asym_preference_active() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        std::env::var("MOSAIC_ASYM_VORZUG")
            .map(|v| !v.is_empty() && v != "0")
            .unwrap_or(false)
    })
}

/// Deterministische Seitenwahl fuer `MOSAIC_ASYM_VORZUG`: welche Spielerseite
/// (0 oder 1) bekommt in DIESER Partie den Bauer-Vorzug. Reproduzierbar
/// (dieselbe Partie ergibt dieselbe Seite) und ueber viele Partien 50/50
/// verteilt (Ziel aus par.3).
///
/// Wiederverwendet den bereits GEPRUEFTEN SplitMix64-Finalizer aus
/// [`crate::net_mcts::game_weight_from_seed`] (net_mcts.rs:1164, Vorbild
/// laut Auftrag) statt einer zweiten Kopie derselben Mischung -- XOR mit
/// einem Distinguisher-Konstante VOR dem Mischen, damit die Seitenwahl NICHT
/// bit-fuer-bit mit einer gleichzeitig aktiven `MOSAIC_WERTUNG_STREUUNG_MAX`-
/// Ableitung DESSELBEN Partie-Seeds korreliert (beide Knoepfe koennten in
/// derselben Partie aktiv sein).
pub(super) fn asym_preference_side(game_seed: u64) -> usize {
    const DISTINGUISHER: u64 = 0xA5A5_A5A5_A5A5_A5A5;
    let w = crate::net_mcts::game_weight_from_seed(game_seed ^ DISTINGUISHER, 1.0);
    if w < 0.5 {
        0
    } else {
        1
    }
}

// ── Klasse W: Wuerfel-Kuppelplatten (asymmetrisches Self-Play) ──────────────
//
// `PREREG_asymmetric_selfplay.md` par.2 (Klasse festgelegt 2026-10-01) und
// par.3a (Bau-Fragen F1-F9 entschieden 2026-10-03), Bauplan
// `evaluations/asymmetric_selfplay_build_plan.md` Abschnitt 4. Kurzform:
//
// * Eine Seite je Partie ist die Wuerfel-Seite ([`dome_dice_side`], Hash aus
//   dem Partie-Seed, der Partie-RNG bleibt unberuehrt).
// * WANN sie eine Platte legt, entscheidet weiter ihre normale Suche (F1).
//   Waehlt diese `ChooseDomeSlot` oder `DrawStackPeek` (F7: beide gleich) und
//   ist kein Teilzug offen, ersetzt [`apply_forced_dome_move`] die gespielte
//   Aktion: Quelle, Platte bzw. Stapeltiefe und Rotation wuerfelt
//   [`roll_dome_dice`], den PLATZ sucht eine eigene Suche mit
//   `MOSAIC_DOME_DICE_SIMS` Simulationen, deterministisch ohne Root-Noise (F6).
// * Der erzwungene Zug laeuft innerhalb EINER Schleifeniteration: kein Record
//   fuer seine Teilschritte, `move_number`/`round_move_index` unveraendert.
// * Alle Zufallszahlen kommen aus eigenen, aus dem Partie-Seed abgeleiteten
//   Stroemen (PREREG_search_rng_split.md), Zaehler = Index der erzwungenen
//   Platte in der Partie (Bauplan 4.4 Schritt 1).
// * Knopf AUS (Default) heisst: kein Getter-Ergebnis wird je gelesen ausser dem
//   Schalter selbst, kein Strom gebaut, kein Record-Feld geschrieben.
