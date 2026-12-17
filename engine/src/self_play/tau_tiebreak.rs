//! Seitenkonfiguration und Stichentscheid der tau-Zugwahl (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Pruefung eines 0/1-Seitenknopfs (`MOSAIC_TAU_TIEBREAK_SIDE`): `"1"` an,
/// `"0"` oder leer aus, alles andere ungueltig (`None`).
fn parse_side_flag(raw: &str) -> Option<bool> {
    match raw.trim() {
        "1" => Some(true),
        "0" | "" => Some(false),
        _ => None,
    }
}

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

// ── Stichentscheid-Seite (PREREG_asymmetric_selfplay.md par.5e1 Frage 3) ─────
//
// Asymmetrisches Self-Play statt Arena (die Arena betritt den tau-Zweig nie,
// par.5e1 "GEAENDERT"): bei `MOSAIC_TAU_TIEBREAK_SIDE=1` spielt je Partie EINE
// Seite mit dem `tau_tiebreak_q`-Modus der Spec bzw. Umgebung, die andere mit
// Modus 0 (Bestand). Seite = Hash aus `game_seed` (Muster [`dome_dice_side`]);
// der Partie-RNG wird weder bei AUS noch bei AN beruehrt. Jeder Record einer
// solchen Partie traegt `tiebreak_side`. Knopf AUS (Default): keine Seitenwahl,
// keine Config-Aenderung, kein Feld. Nicht zusammen mit Klasse W oder
// Ausfluegen (`tiebreak_side_conflict`).

/// Strom der Stichentscheid-Seitenwahl. Eigener Wert, Pruefung in
/// `dome_dice_distinguishers_are_unique`.
pub(crate) const TIEBREAK_SIDE_DISTINGUISHER: u64 = 0x71E8_5EED_B4EA_C0DE;

/// Erzeugungsknopf `MOSAIC_TAU_TIEBREAK_SIDE` (0/1, Default 0 = Bestand).
/// Ungueltig -> AUS mit EINMALIGER Warnung (Parser [`parse_side_flag`]).
pub(crate) fn tau_tiebreak_side_enabled() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_TAU_TIEBREAK_SIDE") {
        Err(_) => false,
        Ok(raw) => parse_side_flag(&raw).unwrap_or_else(|| {
            eprintln!("WARNUNG: MOSAIC_TAU_TIEBREAK_SIDE={raw:?} ist weder 0 noch 1 -- Seitenknopf bleibt AUS.");
            false
        }),
    })
}

/// Welche Seite (0/1) spielt in DIESER Partie mit dem Stichentscheid-Modus?
/// Hash aus `game_seed ^ TIEBREAK_SIDE_DISTINGUISHER`, 50:50 ueber die Seeds.
pub(crate) fn tiebreak_side_for(game_seed: u64) -> usize {
    let w = crate::net_mcts::game_weight_from_seed(game_seed ^ TIEBREAK_SIDE_DISTINGUISHER, 1.0);
    usize::from(w >= 0.5)
}

/// Seitenzuordnung des Stichentscheids (reine Funktion). `enabled = false`:
/// Identitaet (Bestand). `enabled = true`: der Modus kommt aus `base`
/// (Spec bzw. `MOSAIC_TAU_TIEBREAK_Q`); Basis und alle Agenten bekommen Modus
/// 0, nur der Agent der Seite `side` den Modus. `side = None` bei `enabled`
/// (kein Seitenwurf in dieser Partie) laesst beide Agenten auf 0.
pub(crate) fn tiebreak_side_configs(
    base: SearchConfig,
    agents: [SearchConfig; 2],
    enabled: bool,
    side: Option<usize>,
) -> (SearchConfig, [SearchConfig; 2]) {
    if !enabled {
        return (base, agents);
    }
    let mode = base.tau_tiebreak_q;
    let with = |c: SearchConfig, m: u8| SearchConfig { tau_tiebreak_q: m, ..c };
    let off = crate::net_mcts::TAU_TIEBREAK_Q_DEFAULT;
    let agent = |p: usize| with(agents[p], if side == Some(p) { mode } else { off });
    (with(base, off), [agent(0), agent(1)])
}

/// Verbotene Kombinationen des Seitenknopfs, VOR dem Lauf geprueft (reine
/// Funktion). `None` = in Ordnung. Ein Seitenlauf mit Modus 0 waere ein falsch
/// etikettierter Korpus (Feld da, kein Unterschied); W und Ausflug wuerden
/// den Vergleich der beiden Seiten konfundieren bzw. die Seite nicht erben.
pub(crate) fn tiebreak_side_conflict(
    enabled: bool,
    mode: u8,
    dome_dice: bool,
    excursion: bool,
) -> Option<String> {
    if !enabled {
        return None;
    }
    if mode == crate::net_mcts::TAU_TIEBREAK_Q_DEFAULT {
        return Some(
            "MOSAIC_TAU_TIEBREAK_SIDE=1 verlangt einen Stichentscheid-Modus 1 oder 2 \
             (MOSAIC_TAU_TIEBREAK_Q bzw. Spec-Feld tau_tiebreak_q); mit 0 waeren beide Seiten gleich \
             (PREREG_asymmetric_selfplay.md par.5e1)"
                .into(),
        );
    }
    if dome_dice {
        return Some(
            "MOSAIC_TAU_TIEBREAK_SIDE=1 schliesst MOSAIC_DOME_DICE=1 aus: \
             par.5e1 misst G gegen G mit nur einem Unterschied"
                .into(),
        );
    }
    if excursion {
        return Some(
            "MOSAIC_TAU_TIEBREAK_SIDE=1 und MOSAIC_EXCURSION_PROB > 0 schliessen sich aus (wie F8): \
             ein Ausflug erbte die Seite nicht"
                .into(),
        );
    }
    None
}

// ── DAgger-Lehrer: Policy-Ziele eines zweiten Netzes (PREREG_entity_search_generations.md par.6) ──
//
// Bei gesetztem `MOSAIC_LABEL_MODEL` spielt der Schueler (`--model`, `--spec`,
// `--sims`) jede Partie unveraendert. An jeder Drafting-Entscheidung, fuer die
// das Self-Play einen Policy-Record schreibt (inkl. Stapelzug-Teilschritte,
// Mond- und Rueckgabeknoten), sucht ZUSAETZLICH der Lehrer auf dem exakten
// Partiezustand, mit seiner eigenen `SearchConfig`, seinen Sims und seinem
// K2-Tor; der Record traegt dann Lehrer-Policy, Lehrer-`root_q` und
// Lehrer-`root_child_q` und das Feld `label_source: "teacher"`. Wertziele
// (Partieausgang, Bootstrap-Label) bleiben die der Schueler-Partie, Tiling
// bleibt unveraendert (`label_source: "student"`). Die gesuchte Startsetzung
// (`start_by_search`) bekommt ebenso das Lehrer-Ziel.
//
// Die Lehrer-Suche zieht aus einem EIGENEN Strom
// (`derive_search_seed(game_seed ^ TEACHER_SEED_DISTINGUISHER, move_number)`),
// der Partie- und der Such-RNG des Schuelers werden nie beruehrt; die
// thread-lokalen Such-Diagnosezaehler (sie landen im Partie-Log) werden um die
// Lehrer-Suche herum gesichert und zurueckgesetzt
// (`net_mcts::with_search_diagnostics_isolated`). Damit ist der Zugverlauf mit
// Lehrer byte-gleich dem ohne (Test `dagger_teacher_tests`). Die
// Determinisierung der Lehrer-Suche ist dieselbe wie die jeder Suche: aus der
// Sicht des Ziehenden (K8), keine eigene Mischstelle.
//
// Knopf AUS (Default): kein zweites Netz, kein Feld, keine Suche.
