//! Seitenkonfiguration der Wuerfel-Seite (aus self_play.rs ausgelagert; der Stichentscheid-Seitenknopf ist seit Rueckbau Schritt 8 entfernt).

use super::*;

/// Die Such-Konfigurationen EINER Netz-Self-Play-Partie (Klasse W): erstens
/// die Basis fuer alles ausser den Drafting-Agenten (Startsetzung, Platz- und
/// Rueckgabesuchen des erzwungenen Zugs), zweitens je Spieler die des
/// Drafting-Agenten. par.3b: mit Klasse W (`dice_side = Some(d)`) tragen ALLE
/// `dome_dice_side = Some(d)`. par.5d: dazu ALLE
/// `dome_dice_last_round = Some(dice_last_round)`, damit Baum und Schleife
/// dieselbe Rundengrenze sehen. Ohne W: Basis und beide Agenten sind `base`
/// unveraendert (Bestand).
pub(crate) fn side_search_configs(
    base: SearchConfig,
    dice_side: Option<usize>,
    dice_last_round: u32,
) -> (SearchConfig, [SearchConfig; 2]) {
    let base = match dice_side {
        Some(d) => SearchConfig { dome_dice_side: Some(d), dome_dice_last_round: Some(dice_last_round), ..base },
        None => base,
    };
    (base, [base, base])
}
