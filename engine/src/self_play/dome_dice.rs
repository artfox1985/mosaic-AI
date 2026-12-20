//! Kuppel-Würfel: Knöpfe, Wurf, erzwungener Plattenzug und Trigger (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Strom der Seitenwahl (Bauplan 4.7). Eigener Wert je Verbraucher, Pruefung in
/// `all_seed_distinguishers_are_pairwise_distinct`.
pub(crate) const DOME_DICE_SIDE_DISTINGUISHER: u64 = 0xD1CE_51DE_5EED_C0DE;
/// Strom des Wuerfels selbst (Quelle, Platte/Tiefe, Rotation, Rueckgabe-Muenze).
pub(crate) const DOME_DICE_SEED_DISTINGUISHER: u64 = 0xD1CE_D1CE_5EED_C0DE;
/// Strom der Platz- und Rueckgabesuchen des erzwungenen Zugs.
pub(crate) const DOME_DICE_SEARCH_SEED_DISTINGUISHER: u64 = 0xD1CE_5EA2_5EED_C0DE;

/// Quellenregel des Wuerfels (Nutzer 2026-10-03 nach den Sonden, Prereg par.5b:
/// *"mach die muenze fuer die platten wahl von [0-3] mit auslage 1, 2, 3 und
/// stapel"*): gleichverteilt ueber die belegten Auslageplaetze und die oberste
/// Stapelplatte (Tiefe 1, 1 Punkt). Tiefe Stapelziehungen streut bereits ein
/// anderer Knopf. Ersetzt die Muenze plus Tiefen-Obergrenzen R2 7 / R3 3
/// (par.2). Im Lauf-Manifest gemeldet (`engine_config_json` ->
/// `dome_dice_source_rule`).
pub(crate) const DOME_DICE_SOURCE_RULE: &str = "uniform_over_display_slots_and_stack_top";

/// Quellenregel bei `MOSAIC_DOME_DICE_PRIOR_TEMP > 0` (Prereg par.5d3 Punkt 2):
/// dieselben Optionen wie [`DOME_DICE_SOURCE_RULE`], gezogen nach
/// softmax(log prior / T) ueber die Plattenpriors des Netzes je Option
/// ([`tempered_source_weights`]). Im Manifest ueber [`dome_dice_source_rule`].
pub(crate) const DOME_DICE_SOURCE_RULE_PRIOR_TEMPERED: &str = "prior_tempered_over_display_slots_and_stack_top";

/// Untergrenze eines Plattenpriors vor dem Logarithmus (eine Option ohne
/// Prior-Masse bliebe sonst bei jeder Temperatur unziehbar).
pub(crate) const DOME_DICE_PRIOR_FLOOR: f64 = 1e-9;

/// Gueltige Quellenregel dieses Prozesses (Manifest `dome_dice_source_rule`).
pub(crate) fn dome_dice_source_rule() -> &'static str {
    if dome_dice_prior_temp() > 0.0 {
        DOME_DICE_SOURCE_RULE_PRIOR_TEMPERED
    } else {
        DOME_DICE_SOURCE_RULE
    }
}

/// Nicht-negative endliche Zahl mit Obergrenze `max`, sonst `None` (reine
/// Pruefung fuer `MOSAIC_DOME_DICE_PLACE_EPS` und `MOSAIC_DOME_DICE_PRIOR_TEMP`).
fn parse_nonneg_f64_upto(raw: &str, max: f64) -> Option<f64> {
    raw.trim().parse::<f64>().ok().filter(|v| v.is_finite() && (0.0..=max).contains(v))
}

/// Liest einen Zahlen-Knopf der Klasse W; ungesetzt oder leer = 0 (Bestand),
/// ungueltig -> 0 mit Warnung (die Aufrufer cachen per OnceLock).
fn read_dice_f64_env(name: &str, max: f64) -> f64 {
    match std::env::var(name) {
        Err(_) => 0.0,
        Ok(raw) if raw.trim().is_empty() => 0.0,
        Ok(raw) => parse_nonneg_f64_upto(&raw, max).unwrap_or_else(|| {
            eprintln!("WARNUNG: {name}={raw:?} ist keine Zahl in [0, {max}] -- 0 (Bestand) gilt.");
            0.0
        }),
    }
}

/// Prereg par.5d3 Punkt 1, `MOSAIC_DOME_DICE_PLACE_EPS` (Default 0 = Bestand):
/// Spielraum an Siegwahrscheinlichkeit der Platzwahl der Wuerfel-Seite. Bei
/// > 0 wird unter den besuchten Plaetzen mit `Q >= Q_best - eps`
/// ([`place_eps_candidates`]) gleichverteilt aus dem Wuerfelstrom gezogen.
pub(crate) fn dome_dice_place_eps() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_dice_f64_env("MOSAIC_DOME_DICE_PLACE_EPS", 1.0))
}

/// Prereg par.5d3 Punkt 2, `MOSAIC_DOME_DICE_PRIOR_TEMP` (Default 0 = Bestand,
/// Quelle gleichverteilt): Temperatur T der Quellenregel `prior_tempered`.
pub(crate) fn dome_dice_prior_temp() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_dice_f64_env("MOSAIC_DOME_DICE_PRIOR_TEMP", 1000.0))
}

/// Gewichte je Wuerfeloption bei Temperatur `temp` (par.5d3 Punkt 2), Reihenfolge
/// wie in [`roll_dome_dice`]: die belegten Auslageplaetze, dann (falls der
/// Stapel nicht leer ist) die oberste Stapelplatte. Prior je Option = Summe der
/// Priors aller Plattenaktionen dieser Platte (`ChooseDomeSlot` mit ihrer
/// `dome_tile_id`, ueber alle Plaetze und Rotationen) bzw. aller
/// `DrawStackPeek`; Gewicht = softmax(ln(max(prior, Untergrenze)) / T),
/// numerisch im Log-Raum. `None` bei `temp <= 0`, ohne Optionen oder ohne
/// endliche Gewichte (dann zieht der Wuerfel gleichverteilt).
pub(crate) fn tempered_source_weights(state: &GameState, plate_priors: &[(Action, f32)], temp: f64) -> Option<Vec<f64>> {
    if !(temp > 0.0) {
        return None;
    }
    let mut prior: Vec<f64> = state
        .dome_display
        .iter()
        .map(|t| {
            plate_priors
                .iter()
                .filter(|(a, _)| matches!(a, Action::ChooseDomeSlot(m) if m.dome_tile_id == t.tile_id))
                .map(|(_, p)| f64::from(*p))
                .sum()
        })
        .collect();
    if !state.dome_tile_pool.is_empty() {
        prior.push(
            plate_priors.iter().filter(|(a, _)| matches!(a, Action::DrawStackPeek)).map(|(_, p)| f64::from(*p)).sum(),
        );
    }
    tempered_weights(&prior, temp)
}

/// softmax(ln(max(p, Untergrenze)) / T) ueber `prior`, im Log-Raum (reine
/// Funktion, Kern von [`tempered_source_weights`]).
pub(crate) fn tempered_weights(prior: &[f64], temp: f64) -> Option<Vec<f64>> {
    if prior.is_empty() || !(temp > 0.0) {
        return None;
    }
    let logs: Vec<f64> = prior.iter().map(|p| p.max(DOME_DICE_PRIOR_FLOOR).ln() / temp).collect();
    let top = logs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if !top.is_finite() {
        return None;
    }
    let w: Vec<f64> = logs.iter().map(|l| (l - top).exp()).collect();
    let s: f64 = w.iter().sum();
    (s.is_finite() && s > 0.0).then(|| w.iter().map(|x| x / s).collect())
}

/// Ein Index nach normierten Gewichten, EINE Gleitkommazahl aus `rng`.
fn weighted_pick_normalized<R: Rng + ?Sized>(weights: &[f64], rng: &mut R) -> usize {
    let mut r: f64 = rng.random::<f64>();
    for (i, w) in weights.iter().enumerate() {
        if r < *w {
            return i;
        }
        r -= w;
    }
    weights.len().saturating_sub(1)
}

/// Prereg par.5d3 Punkt 1: Indizes (in `stats`) der besuchten Plaetze mit
/// `Q >= Q_best - eps`, `Q_best` = hoechstes Q unter den besuchten. `stats` =
/// (Aktion, Besuche, Q) der Platzsuche. Leer, wenn kein Platz besucht wurde.
pub(crate) fn place_eps_candidates(stats: &[(Action, u32, f64)], eps: f64) -> Vec<usize> {
    let best = stats.iter().filter(|(_, v, _)| *v > 0).map(|(_, _, q)| *q).fold(f64::NEG_INFINITY, f64::max);
    if !best.is_finite() {
        return Vec::new();
    }
    stats
        .iter()
        .enumerate()
        .filter(|(_, (_, v, q))| *v > 0 && *q >= best - eps)
        .map(|(i, _)| i)
        .collect()
}

/// Default von `MOSAIC_DOME_DICE_SIMS` (Prereg par.2 Punkt 4: 600 Sims).
pub(crate) const DOME_DICE_SIMS_DEFAULT: u32 = 600;

/// Default von `MOSAIC_DOME_DICE_LAST_ROUND` (Prereg par.5d): die letzte
/// Plattenrunde, also wuerfeln in ALLEN Plattenrunden 1..4 wie vor par.5d.
pub(crate) const DOME_DICE_LAST_ROUND_DEFAULT: u32 = crate::state::NUM_ROUNDS - 1;

/// Einheitliche Auswertung eines 0/1-Knopfs (Code-Review 2026-10-02 Befund
/// 21): getrimmt; `"1"` an, `"0"` aus, leer = `default`; alles andere ist
/// ungueltig (`None`). Vorher werteten die Knoepfe uneinheitlich aus (jeder
/// nicht-leere Wert ausser `"0"` schaltete ein, auch `"false"`; oder ohne Trim).
/// Die Werte, die Rezepte und Ketten setzen (`"1"`, `"0"`, ungesetzt), wirken
/// unveraendert.
pub(crate) fn parse_flag01(raw: &str, default: bool) -> Option<bool> {
    match raw.trim() {
        "1" => Some(true),
        "0" => Some(false),
        "" => Some(default),
        _ => None,
    }
}

/// Liest einen 0/1-Knopf ueber [`parse_flag01`]; ungesetzt = `default`, ein
/// ungueltiger Wert faellt LAUT (eine Zeile auf stderr) auf `default` zurueck,
/// Muster [`dome_dice_enabled`]. Die Aufrufer cachen per OnceLock, die Warnung
/// erscheint also einmal je Prozess.
pub(crate) fn read_flag01_env(name: &str, default: bool) -> bool {
    match std::env::var(name) {
        Err(_) => default,
        Ok(raw) => parse_flag01(&raw, default).unwrap_or_else(|| {
            eprintln!(
                "⚠️  {name}={raw:?} ist weder 0 noch 1 -- Default {} gilt.",
                u8::from(default)
            );
            default
        }),
    }
}

/// `MOSAIC_DOME_DICE` als reine Pruefung: `"1"` an, `"0"` oder leer aus,
/// alles andere ungueltig (`None`).
pub(super) fn parse_dome_dice_flag(raw: &str) -> Option<bool> {
    match raw.trim() {
        "1" => Some(true),
        "0" | "" => Some(false),
        _ => None,
    }
}

/// Erzeugungsknopf `MOSAIC_DOME_DICE` (0/1, Default 0 = Bestand): schaltet die
/// Klasse W im Netz-Self-Play ein. Ungueltig -> AUS mit EINMALIGER Warnung
/// (OnceLock, Muster [`return_order_random_p`]).
pub(crate) fn dome_dice_enabled() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_DOME_DICE") {
        Err(_) => false,
        Ok(raw) => parse_dome_dice_flag(&raw).unwrap_or_else(|| {
            eprintln!("⚠️  MOSAIC_DOME_DICE={raw:?} ist weder 0 noch 1 -- Klasse W bleibt AUS.");
            false
        }),
    })
}

/// `MOSAIC_DOME_DICE_SIMS` als reine Pruefung: positive ganze Zahl, sonst `None`.
pub(super) fn parse_dome_dice_sims(raw: &str) -> Option<u32> {
    raw.trim().parse::<u32>().ok().filter(|&n| n > 0)
}

/// Sim-Budget der Platzsuche der Wuerfel-Seite (Default 600). Ungueltig ->
/// Default mit EINMALIGER Warnung.
pub(crate) fn dome_dice_sims() -> u32 {
    static CELL: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_DOME_DICE_SIMS") {
        Err(_) => DOME_DICE_SIMS_DEFAULT,
        Ok(raw) => parse_dome_dice_sims(&raw).unwrap_or_else(|| {
            eprintln!(
                "⚠️  MOSAIC_DOME_DICE_SIMS={raw:?} ist keine positive ganze Zahl -- Default \
                 {DOME_DICE_SIMS_DEFAULT}."
            );
            DOME_DICE_SIMS_DEFAULT
        }),
    })
}

/// `MOSAIC_DOME_DICE_LAST_ROUND` als reine Pruefung: ganze Zahl 1..4 (die
/// Plattenrunden), sonst `None`.
pub(super) fn parse_dome_dice_last_round(raw: &str) -> Option<u32> {
    raw.trim().parse::<u32>().ok().filter(|n| (1..=DOME_DICE_LAST_ROUND_DEFAULT).contains(n))
}

/// Eroeffnungs-Wuerfel (Prereg par.5d): letzte Runde, in der die Wuerfel-Seite
/// wuerfelt (Default 4 = alle Plattenrunden, Bestand). Ungueltig -> Default mit
/// EINMALIGER Warnung (Muster [`dome_dice_sims`]). Gelesen nur bei
/// `MOSAIC_DOME_DICE=1` (`play_net_self_play_game`); die Wirkung traegt danach
/// `SearchConfig::dome_dice_last_round`, Regel in [`in_dome_dice_phase`].
pub(crate) fn dome_dice_last_round() -> u32 {
    static CELL: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_DOME_DICE_LAST_ROUND") {
        Err(_) => DOME_DICE_LAST_ROUND_DEFAULT,
        Ok(raw) => parse_dome_dice_last_round(&raw).unwrap_or_else(|| {
            eprintln!(
                "⚠️  MOSAIC_DOME_DICE_LAST_ROUND={raw:?} ist keine ganze Zahl 1..{DOME_DICE_LAST_ROUND_DEFAULT} \
                 -- Default {DOME_DICE_LAST_ROUND_DEFAULT}."
            );
            DOME_DICE_LAST_ROUND_DEFAULT
        }),
    })
}

/// DIE Rundengrenze der Wuerfelphase (Prereg par.5d, Eroeffnungs-Wuerfel): liegt
/// Runde `round_number` in der Wuerfelphase einer W-Partie mit Grenze
/// `last_round`? `None` = keine Grenze (Default, alle Runden bis
/// [`DOME_DICE_LAST_ROUND_DEFAULT`]). Einzige Stelle der Regel; Verbraucher:
/// [`dome_dice_open_state`] (Ausloeser der echten Partie, Weg-C-Zusammenfassung
/// und ueber `net_mcts::dome_dice_chance_applies` die Plattenkante im Baum) und
/// das Record-Feld `dice_phase` ([`stamp_dome_dice_counters`]). Runde 5 hat keine
/// Plattenzuege; ob dort gewuerfelt werden kann, entscheidet zusaetzlich
/// `dome_dice_open_state`.
pub(crate) fn in_dome_dice_phase(round_number: u32, last_round: Option<u32>) -> bool {
    round_number <= last_round.unwrap_or(DOME_DICE_LAST_ROUND_DEFAULT)
}

/// Welche Seite (0/1) ist in DIESER Partie die Wuerfel-Seite (Bauplan 4.7):
/// Hash aus `game_seed ^ DOME_DICE_SIDE_DISTINGUISHER` ueber den bereits
/// genutzten SplitMix64-Finalizer (shaping.rs:344), Muster
/// des (entfernten) `asym_preference_side`. Der Partie-RNG wird nicht beruehrt. Mit dem
/// Startspieler (Partie-RNG, `run_net_self_play`) ist die Seite NICHT per
/// Konstruktion balanciert; `dome_dice_side_balance` prueft die 2x2-Tafel.
pub(crate) fn dome_dice_side(game_seed: u64) -> usize {
    let w = crate::net_mcts::game_weight_from_seed(game_seed ^ DOME_DICE_SIDE_DISTINGUISHER, 1.0);
    usize::from(w >= 0.5)
}

/// Gewuerfelte Quelle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DiceRollSource {
    /// Diese offene Platte der Auslage.
    Display { tile_id: usize },
    /// `depth` Platten ziehen und die letzte behalten; `depth_max` ist die
    /// Obergrenze, aus der gewuerfelt wurde (Diagnose).
    Stack { depth: usize, depth_max: usize },
}

/// Ergebnis EINES Wuerfelwurfs (Bauplan 4.2), vollstaendig VOR jeder Suche.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DiceRoll {
    pub(crate) source: DiceRollSource,
    /// 0/90/180/270.
    pub(crate) rotation: u32,
    /// Knotentor an: vorab gewuerfelter Rueckgabekopf (F4), `None` = Suche.
    pub(crate) return_first: Option<usize>,
    /// Knotentor aus: gestreute volle Rueckgabe-Reihenfolge, `None` = Ziehreihenfolge.
    pub(crate) return_order: Option<Vec<usize>>,
}

/// Der Wuerfel als REINE Funktion von Zustand und Strom (Bauplan 4.2). Feste
/// Ziehreihenfolge: (1) Quelle (`random_range(0..optionen)`) gleichverteilt
/// ueber die belegten Auslageplaetze und, wenn der Stapel nicht leer ist, die
/// oberste Stapelplatte ([`DOME_DICE_SOURCE_RULE`]); ein leerer Auslageplatz
/// faellt weg, als wuerde ein Vierer-Wuerfel dort neu geworfen; (2) Rotation
/// (`random_range(0..4)`). Die Rueckgabe-Muenze (F4) faellt nur bei mindestens
/// [`RETURN_ORDER_MIN_REST`] Restplatten, mit Tiefe 1 also nie; sie bleibt fuer
/// den allgemeinen Stapelfall stehen.
///
/// Beide Quellen leer -> `None`; laut Bauplan Abschnitt 2 (HERLEITUNG) bei
/// offener Pflicht unerreichbar, [`apply_forced_dome_move`] macht daraus einen
/// Fehler (die Schleife bricht dann mit `panic!` ab, kein stiller Rueckfall).
///
/// `gate_on` = `extended_action_nodes` der Wuerfel-Seite: an -> Kopf als
/// Position (`ChooseReturnFirst`), aus -> volle Reihenfolge fuer
/// `ChooseDrawStackSlot` (Muster [`sample_random_return_order`]).
///
/// `source_weights` (par.5d3 Punkt 2, `prior_tempered`): `None` = Bestand,
/// gleichverteilt mit `random_range(0..optionen)`; `Some(w)` mit einem
/// normierten Gewicht je Option ([`tempered_source_weights`]) = Ziehung nach
/// diesen Gewichten mit EINER Gleitkommazahl. Passt die Laenge nicht, gilt der
/// Bestand (darf nicht vorkommen, `debug_assert`).
pub(crate) fn roll_dome_dice<R: Rng + ?Sized>(
    state: &GameState,
    gate_on: bool,
    return_p: f64,
    source_weights: Option<&[f64]>,
    rng: &mut R,
) -> Option<DiceRoll> {
    let display_n = state.dome_display.len();
    let options = display_n + usize::from(!state.dome_tile_pool.is_empty());
    if options == 0 {
        return None;
    }
    debug_assert!(source_weights.is_none_or(|w| w.len() == options), "Gewichte je Wuerfeloption");
    let pick = match source_weights {
        Some(w) if w.len() == options => weighted_pick_normalized(w, rng),
        _ => rng.random_range(0..options),
    };
    let source = if pick < display_n {
        DiceRollSource::Display { tile_id: state.dome_display[pick].tile_id }
    } else {
        DiceRollSource::Stack { depth: 1, depth_max: 1 }
    };
    let rotation = [0u32, 90, 180, 270][rng.random_range(0..4usize)];
    let mut return_first = None;
    let mut return_order = None;
    if let DiceRollSource::Stack { depth, .. } = source {
        // Rest in Ziehreihenfolge: die obersten `depth - 1` Platten (gezogen wird
        // mit `remove(0)`, game.rs:231; behalten wird die d-te).
        let rest: Vec<usize> = state.dome_tile_pool[..depth - 1].iter().map(|t| t.tile_id).collect();
        if return_p > 0.0 && rest.len() >= RETURN_ORDER_MIN_REST && return_order_round_allowed(state.round_number) {
            if gate_on {
                if rng.random::<f64>() < return_p {
                    let n = rest.len().min(RETURN_ORDER_MAX_PERMUTED);
                    return_first = Some(rng.random_range(0..n));
                }
            } else {
                return_order = sample_random_return_order(return_p, &rest, rng);
            }
        }
    }
    Some(DiceRoll { source, rotation, return_first, return_order })
}

/// Was der Wuerfel-Zug zum Spielen braucht (nur im Netz-Self-Play gebaut,
/// `play_net_self_play_game_with_dice`).
#[derive(Clone, Copy)]
pub(crate) struct DomeDiceConfig<'a> {
    /// Wuerfel-Seite dieser Partie ([`dome_dice_side`]).
    pub(crate) side: usize,
    pub(crate) net: &'a Net,
    /// Sims der Platzsuche (`MOSAIC_DOME_DICE_SIMS`).
    pub(crate) place_sims: u32,
    /// Sims der Rueckgabesuche, falls die Muenze NICHT gefallen ist: die
    /// Sockel-Sims der Partie (Bauplan 4.4 Schritt 6).
    pub(crate) return_sims: u32,
    pub(crate) c_puct: f64,
    /// Traegt auch die Rundengrenze der Wuerfelphase
    /// (`SearchConfig::dome_dice_last_round`, par.5d), siehe [`Self::last_round`].
    pub(crate) search_config: SearchConfig,
}

impl DomeDiceConfig<'_> {
    /// Rundengrenze der Wuerfelphase dieser Partie (par.5d). Bewusst aus der
    /// `SearchConfig` gelesen statt als eigenes Feld: Schleife und Baum sehen so
    /// dieselbe Zahl.
    pub(crate) fn last_round(&self) -> Option<u32> {
        self.search_config.dome_dice_last_round
    }
}

/// Ergebnis eines erzwungenen Plattenzugs (Diagnose und Record-Feld F9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ForcedDomeOutcome {
    pub(crate) round: u32,
    /// `true` = Stapel, `false` = Auslage.
    pub(crate) from_stack: bool,
    /// Verlangte Tiefe d (0 bei Auslage).
    pub(crate) depth: usize,
    pub(crate) depth_max: usize,
    /// Wie viele der gezogenen Positionen aus dem unbekannten Praefix, dem
    /// eigenen und fremden bekannten Block kamen (Stand VOR dem ersten Peek,
    /// state.rs:169-188).
    pub(crate) from_prefix: usize,
    pub(crate) from_own_block: usize,
    pub(crate) from_foreign_block: usize,
    /// Tatsaechlich bezahlte Punkte (Zahlung gedeckelt, board.rs `apply_paid_cost`).
    pub(crate) paid: i32,
    pub(crate) rotation: u32,
    /// Zahl der Wurzelkandidaten der Platzsuche (1 = keine Suche, E12).
    pub(crate) slots: usize,
    /// Rueckgabe: "none" (kein Knoten, keine Wahl), "random" (Muenze gefallen),
    /// "search" (Knoten per Suche), "single" (Knoten mit einem Kandidaten).
    pub(crate) return_mode: &'static str,
    /// par.3c: der Platzwahl-Record (Zustand unmittelbar vor der Platzwahl,
    /// Ziel der Platzsuche, `dice_place`/`dice_place_ids`), `None`, wenn es nur
    /// einen Platz gab (keine Suche, kein Entscheid). Die Schleife schiebt ihn
    /// hinter den Ausloeser-Record und stempelt `forced_domes_before`.
    pub(crate) place_record: Option<Map<String, Value>>,
}

impl ForcedDomeOutcome {
    /// Ein Tupel der `[dome_dice]`-Zeile (Bauplan 4.6).
    pub(super) fn diag_tuple(&self) -> String {
        format!(
            "(r{},{},d={},max={},pre={},own={},foreign={},paid={},rot={},slots={},ret={})",
            self.round,
            if self.from_stack { "stack" } else { "display" },
            self.depth,
            self.depth_max,
            self.from_prefix,
            self.from_own_block,
            self.from_foreign_block,
            self.paid,
            self.rotation,
            self.slots,
            self.return_mode
        )
    }

    /// Record-Feld `dome_dice_cost` (F9): `[verlangte Tiefe, bezahlte Punkte]`.
    /// Bei Auslage-Quelle `[0, 0]` (ENTSCHEID beim Bau: das Feld steht nach
    /// JEDEM erzwungenen Zug, damit die Zahl der Felder gleich der Zahl der
    /// erzwungenen Platten ist und eine Auswertung nicht zwischen "Auslage" und
    /// "Feld fehlt" unterscheiden muss).
    pub(super) fn cost_field(&self) -> Value {
        json!([self.depth, self.paid])
    }
}

/// Record-Felder der Klasse W, die je Record verschieden sind (Bauplan 4.6):
/// `forced_domes_before` immer, `dome_dice_cost` nur am ersten Record nach
/// einem erzwungenen Zug (`pending` wird dabei verbraucht). Aufgerufen nur bei
/// aktivem Knopf; `dome_dice_side` stempelt die Schleife am Partieende.
/// par.5d: `dice_phase` immer, `true` genau dann, wenn die Runde des
/// Record-Zustands `round_number` in der Wuerfelphase liegt
/// ([`in_dome_dice_phase`] mit der Grenze `last_round`).
pub(super) fn stamp_dome_dice_counters(
    m: &mut Map<String, Value>,
    forced_before: u32,
    pending: &mut Option<Value>,
    round_number: u32,
    last_round: Option<u32>,
) {
    m.insert("forced_domes_before".into(), json!(forced_before));
    m.insert("dice_phase".into(), json!(in_dome_dice_phase(round_number, last_round)));
    if let Some(cost) = pending.take() {
        m.insert("dome_dice_cost".into(), cost);
    }
}

/// Herkunft der obersten `depth` Pool-Positionen aus Sicht von `player`, VOR dem
/// Ziehen: (Praefix, eigener Block, fremder Block). Gezogen wird erst das
/// unbekannte Praefix, dann der aelteste Block von oben (state.rs:178-188).
fn classify_drawn_positions(state: &GameState, player: usize, depth: usize) -> (usize, usize, usize) {
    let prefix = state.dome_pool_unknown_prefix_len();
    let (mut pre, mut own, mut foreign) = (0usize, 0usize, 0usize);
    for i in 0..depth {
        if i < prefix {
            pre += 1;
            continue;
        }
        let mut off = i - prefix;
        for b in &state.dome_pool_known_blocks {
            if off < b.len {
                if b.returner == player {
                    own += 1;
                } else {
                    foreign += 1;
                }
                break;
            }
            off -= b.len;
        }
    }
    (pre, own, foreign)
}

/// Ausgaben einer Suche des erzwungenen Zugs, die der Platzwahl-Record (par.3c)
/// braucht: Policy-Ziel, Wurzel-Q, completed-Q je Kandidat, Rueckfall-Flagge,
/// `root_win_p` und die Margin-Momente der Wurzel (par.5d, `root_margin_mean`,
/// `root_margin_sq_mean`).
type DiceSearchTargets = (Vec<Value>, Option<f64>, Vec<f64>, bool, Option<f64>, Option<(f64, f64)>);

/// Form-Feld (`PREREG_entity_shared_base_towers.md` par.5d): schreibt
/// `root_margin_mean` und `root_margin_sq_mean` an den Stellen von `root_win_p`.
/// Vorher entfernt (Lehrer-Ueberschreibung wie bei `root_win_p`); ohne Momente
/// (jedes Bestandsnetz) fehlen beide Felder.
pub(super) fn set_root_margin_fields(m: &mut Map<String, Value>, root_margin: Option<(f64, f64)>) {
    m.remove("root_margin_mean");
    m.remove("root_margin_sq_mean");
    if let Some((mean, sq_mean)) = root_margin {
        m.insert("root_margin_mean".into(), json!(mean));
        m.insert("root_margin_sq_mean".into(), json!(sq_mean));
    }
}

/// Eine Suche ueber `drafting_actions(state)` (schon vom Pin gefiltert),
/// deterministisch und ohne Root-Noise (F6). Bei nur einer Aktion keine Suche
/// (dritter Wert `None`). Sonst liefert sie die Ziele der Suche mit
/// ([`DiceSearchTargets`]); ob daraus ein Record wird, entscheidet der Aufrufer
/// (nur die Platzwahl schreibt einen, par.3c).
fn dice_search_choice(
    game: &Game,
    cfg: &DomeDiceConfig<'_>,
    sims: u32,
    seed: u64,
    move_number: u64,
) -> (Action, usize, Option<DiceSearchTargets>, Vec<(Action, u32, f64)>) {
    let actions = drafting_actions(&game.state);
    if actions.len() == 1 {
        return (actions[0].clone(), 1, None, Vec::new());
    }
    let mut rng = StdRng::seed_from_u64(seed);
    let _ = crate::net_mcts::take_last_root_win_p();
    let _ = crate::net_mcts::take_last_root_margin();
    // par.5d3 Punkt 1: derselbe Rumpf wie `net_drafting_policy_with_fallback_flag`
    // (gleiche Suche, gleicher RNG-Verbrauch), zusaetzlich die Wurzelstatistik
    // (Aktion, Besuche, Q) fuer das eps-Fenster der Platzwahl.
    let (chosen, policy, root_q, child_q, fallback, _kl, stats) = net_drafting_policy_with_stats(
        cfg.net,
        &game.state,
        &actions,
        sims,
        cfg.c_puct,
        &mut rng,
        false, // add_root_noise (F6)
        true,  // deterministic: argmax der Besuche, Gleichstand nach Q (F6)
        move_number,
        None,
        &cfg.search_config,
    );
    let root_win_p = crate::net_mcts::take_last_root_win_p();
    let root_margin = crate::net_mcts::take_last_root_margin();
    (chosen, actions.len(), Some((policy, root_q, child_q, fallback, root_win_p, root_margin)), stats)
}

/// par.3c: der Platzwahl-Record der gewuerfelten Platte. `state` ist der
/// Zustand unmittelbar VOR der Platzwahl (Ziehungen ausgefuehrt, Pin gesetzt;
/// der Pin selbst steht nicht in `state_to_json`). `valid_actions` ist die
/// vom Pin gefilterte Liste, `dice_place_ids` dieselben Aktionen als
/// Policy-IDs (sortiert, eindeutig) -- die Maske im Training
/// (`corpus_dataset.py`, `restrict_mask_to_dice_place_ids`) laesst den
/// Policy-Verlust nur ueber diese IDs laufen. Felder sonst wie im
/// Drafting-Record der Schleife (`root_q`, `root_child_q`, Rueckfall-Flagge);
/// Wertziele stempelt die Schleife am Partieende wie bei jedem Record.
fn dice_place_record(state: &GameState, targets: &DiceSearchTargets) -> Map<String, Value> {
    let (policy, root_q, child_q, fallback, root_win_p, root_margin) = targets;
    let actions = drafting_actions(state);
    let mut ids: Vec<usize> = actions.iter().map(|a| action_to_id_direct(state, a)).collect();
    ids.sort_unstable();
    ids.dedup();
    let mut m = Map::new();
    m.insert("state".into(), state_to_json(state, true));
    // Hier traegt das Zusatzfeld auch den Pin (`dome_dice_pin_exact`), der in
    // `state` fehlt.
    m.insert(STATE_EXACT_FIELDS_KEY.into(), state_exact_fields_json(state));
    m.insert("policy".into(), Value::Array(policy.clone()));
    m.insert("valid_actions".into(), Value::Array(actions.iter().map(|a| action_to_env_dict(state, a)).collect()));
    m.insert("moon_order_target".into(), Value::Null);
    m.insert("player".into(), json!(state.current_player));
    if let Some(rq) = root_q {
        m.insert("root_q".into(), json!(rq));
    }
    if let Some(p) = root_win_p {
        m.insert("root_win_p".into(), json!(p));
    }
    set_root_margin_fields(&mut m, *root_margin);
    if let Some(v) = root_child_q_field(child_q) {
        m.insert("root_child_q".into(), v);
    }
    // Rueckfall wie in `NetSelfPlayAgent::decide`: Ziel ungueltig plus Flagge.
    if *fallback {
        m.insert("policy_target_valid".into(), json!(false));
    }
    if let Some(v) = fallback_random_action_field(*fallback) {
        m.insert("fallback_random_action".into(), v);
    }
    m.insert("dice_place".into(), json!(true));
    m.insert("dice_place_ids".into(), json!(ids));
    m
}

/// Der erzwungene Plattenzug der Wuerfel-Seite (Bauplan 4.4), komplett
/// innerhalb EINER Schleifeniteration. Alle Teilzuege direkt ueber
/// `game.apply_drafting`, NICHT ueber `apply_chosen_action_with` (dessen
/// Peek-Zweig koennte den Sammelaufloeser starten, self_play.rs
/// `apply_chosen_action_with`). Schreibt selbst keinen Record (seit par.3c
/// liefert es den Platzwahl-Record in `ForcedDomeOutcome::place_record` an die
/// Schleife), beruehrt weder `move_number` noch den Partie-RNG; `move_number` geht nur an die Suche
/// (wirkungslos bei `deterministic = true`, siehe
/// `net_drafting_policy_with_fallback_flag`).
///
/// Vorbedingung (vom Aufrufer geprueft): die Wuerfel-Seite ist am Zug, Runde
/// 1..4, kein Teilzug offen, kein Pin gesetzt.
pub(crate) fn apply_forced_dome_move(
    game: &mut Game,
    cfg: &DomeDiceConfig<'_>,
    game_seed: u64,
    forced_index: u64,
    move_number: u64,
) -> Result<ForcedDomeOutcome, String> {
    let player = game.state.current_player;
    debug_assert_eq!(player, cfg.side);
    debug_assert!(game.state.dome_dice_pin.is_none());
    let round = game.state.round_number;
    let gate_on = game.state.extended_action_nodes[player];
    // (1) Wuerfeln aus dem eigenen Strom, Zaehler = Index der erzwungenen Platte.
    let mut dice_rng =
        StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(game_seed ^ DOME_DICE_SEED_DISTINGUISHER, forced_index));
    // par.5d3 Punkt 2: bei Temperatur > 0 die Plattenpriors EINES Forward-Passes
    // am Zustand (kein RNG-Zug); bei 0 (Default) wird nichts gerechnet.
    let prior_temp = dome_dice_prior_temp();
    let source_weights = if prior_temp > 0.0 {
        let priors = crate::net_mcts::dome_plate_priors(cfg.net, &game.state);
        tempered_source_weights(&game.state, &priors, prior_temp)
    } else {
        None
    };
    let roll = roll_dome_dice(&game.state, gate_on, return_order_random_p(), source_weights.as_deref(), &mut dice_rng)
        .ok_or_else(|| "Wuerfel: Auslage und Stapel leer bei offener Pflicht".to_string())?;
    // (2)-(4) Quelle ausfuehren, Pin mit Rotation und (falls gefallen)
    // Rueckgabe setzen -- derselbe Helfer wie im Zufallsknoten der Suche
    // (par.3b), damit Baum und echter Zug dieselben Teilzuege machen.
    let score_before = game.state.players[player].score;
    let (from_stack, depth, depth_max, (from_prefix, from_own_block, from_foreign_block)) = match roll.source {
        DiceRollSource::Display { .. } => (false, 0, 0, (0, 0, 0)),
        DiceRollSource::Stack { depth, depth_max } => {
            (true, depth, depth_max, classify_drawn_positions(&game.state, player, depth))
        }
    };
    apply_dice_roll(game, &roll)?;
    let paid = score_before - game.state.players[player].score;
    // (5) Platzsuche (eigener Strom, Zaehler 2k).
    let search_seed = |ctr: u64| {
        crate::net_mcts::derive_search_seed(game_seed ^ DOME_DICE_SEARCH_SEED_DISTINGUISHER, ctr)
    };
    let (mut place, slots, targets, place_stats) =
        dice_search_choice(game, cfg, cfg.place_sims, search_seed(forced_index * 2), move_number);
    debug_assert!(matches!(place, Action::ChooseDomeSlot(_) | Action::ChooseDrawStackSlot(_)));
    // par.5d3 Punkt 1: Platz aus dem eps-Fenster, gleichverteilt aus dem
    // WUERFELstrom (hinter dem Wurf). Bei eps 0 (Default) kein Zug, kein Feld.
    // Das Policy-Ziel des Platzwahl-Records bleibt die Suche.
    let place_eps = dome_dice_place_eps();
    let mut eps_pick: Option<usize> = None;
    if place_eps > 0.0 && slots > 1 {
        let cands = place_eps_candidates(&place_stats, place_eps);
        if !cands.is_empty() {
            let k = dice_rng.random_range(0..cands.len());
            place = place_stats[cands[k]].0.clone();
            eps_pick = Some(cands.len());
        }
    }
    // par.3c: Platzwahl-Record aus dem Zustand VOR der Platzwahl, nur bei einer
    // echten Suche (mehr als ein Platz).
    let place_record = targets.as_ref().map(|t| {
        let mut m = dice_place_record(&game.state, t);
        if let Some(n) = eps_pick {
            m.insert("dice_place_eps_pick".into(), json!(n));
        }
        m
    });
    game.apply_drafting(&place)?;
    // (6) Rueckgabeknoten, nur falls er sich oeffnet (game.rs `return_order_node_applies`).
    let return_mode = if game.state.pending_return_order.is_some() {
        if roll.return_first.is_some() {
            let (a, _, _, _) = dice_search_choice(game, cfg, cfg.return_sims, 0, move_number);
            game.apply_drafting(&a)?;
            "random"
        } else {
            let (a, n, _, _) =
                dice_search_choice(game, cfg, cfg.return_sims, search_seed(forced_index * 2 + 1), move_number);
            game.apply_drafting(&a)?;
            if n == 1 { "single" } else { "search" }
        }
    } else if roll.return_order.is_some() {
        "random"
    } else {
        "none"
    };
    // (7) Rotation: der Pin laesst genau eine Aktion zu; sie loescht ihn und
    // wechselt den Spieler (game.rs `ChooseDomeRotation`).
    game.apply_drafting(&Action::ChooseDomeRotation(roll.rotation))?;
    debug_assert!(game.state.dome_dice_pin.is_none());
    Ok(ForcedDomeOutcome {
        round,
        from_stack,
        depth,
        depth_max,
        from_prefix,
        from_own_block,
        from_foreign_block,
        paid,
        rotation: roll.rotation,
        slots,
        return_mode,
        place_record,
    })
}

/// Schritte (2)-(4) eines Wuerfelwurfs OHNE Suche (Bauplan 4.4): bei
/// Stapelquelle `depth` Ziehungen ueber `apply_drafting` (Kosten -1 je Peek wie
/// im echten Zug), dann den Pin mit Quelle, Rotation und (falls gefallen)
/// Rueckgabe setzen. Gemeinsamer Kern von [`apply_forced_dome_move`] (echter
/// Zug) und dem Zufallsknoten der Netz-Suche (`net_mcts::dice_chance_step`,
/// `PREREG_asymmetric_selfplay.md` par.3b). Vorbedingung wie dort: die
/// Wuerfel-Seite ist am Zug, kein Teilzug offen, kein Pin gesetzt.
pub(crate) fn apply_dice_roll(game: &mut Game, roll: &DiceRoll) -> Result<(), String> {
    let player = game.state.current_player;
    let source = match roll.source {
        DiceRollSource::Display { tile_id } => crate::moves::DomeDiceSource::Display { tile_id },
        DiceRollSource::Stack { depth, .. } => {
            for _ in 0..depth {
                game.apply_drafting(&Action::DrawStackPeek)?;
            }
            // K2 (Tor an): die Tiefe hat der Wuerfel festgelegt, also hier auch
            // aufhoeren. Bei Tor aus ist `can_stop_draw_stack` false (Bestand).
            if crate::game::can_stop_draw_stack(&game.state) {
                game.apply_drafting(&Action::StopDrawStack)?;
            }
            // Die d-te gezogene Platte (push-Reihenfolge, game.rs:233).
            let chosen_id = game
                .state
                .pending_stack_draw
                .get(depth.wrapping_sub(1))
                .ok_or_else(|| format!("Wuerfel: Tiefe {depth} ohne gezogene Platte"))?
                .tile_id;
            crate::moves::DomeDiceSource::Stack { chosen_id }
        }
    };
    game.state.dome_dice_pin = Some(crate::moves::DomeDicePin {
        player,
        source,
        rotation: roll.rotation,
        return_first: roll.return_first,
        return_order: roll.return_order.clone(),
    });
    Ok(())
}

/// Hoechstzahl erzwungener Schritte in [`apply_forced_pin_steps`]: ein
/// W-Plattenzug hat nach der Platzwahl hoechstens Rueckgabekopf und Rotation
/// (plus bei einem einzigen Platz die Platzwahl selbst), die Schranke ist reine
/// Absicherung gegen eine Endlosschleife.
const FORCED_PIN_STEPS_MAX: usize = 8;

/// par.3b1 (Nutzer-Entscheid 2026-10-03): erzwungene Ein-Aktions-Schritte
/// innerhalb eines festgenagelten W-Plattenzugs direkt anwenden. Solange der
/// Pin dem Spieler am Zug gehoert und `drafting_actions` genau EINE Aktion
/// anbietet (Platz bei einem einzigen freien Platz, gewuerfelter Rueckgabekopf,
/// Rotation), wird sie ueber `apply_drafting` angewandt -- Kosten,
/// Spielerwechsel und Pin-Loeschung passieren also genau dort, wo sie im
/// echten Zug passieren. Mehr als eine Aktion (eine echte Platz- oder
/// Rueckgabewahl) oder kein Pin: Halt. Rueckgabe: Zahl der angewandten Schritte.
/// Verbraucher ist die Suche (`net_mcts::apply_tree_action`), die damit fuer
/// diese Schritte weder Baumknoten noch Netzaufruf braucht.
pub(crate) fn apply_forced_pin_steps(game: &mut Game) -> Result<usize, String> {
    let mut applied = 0usize;
    while applied < FORCED_PIN_STEPS_MAX {
        let st = &game.state;
        let pinned_mover = st.dome_dice_pin.as_ref().is_some_and(|p| p.player == st.current_player);
        if !pinned_mover || st.phase != Phase::Drafting {
            break;
        }
        let actions = drafting_actions(st);
        if actions.len() != 1 {
            break;
        }
        game.apply_drafting(&actions[0])?;
        applied += 1;
    }
    Ok(applied)
}

/// Zustandsteil des Ausloesers (Bauplan 4.3): Runde 1..4 und in der
/// Wuerfelphase ([`in_dome_dice_phase`], par.5d), kein Teilzug offen, kein
/// Pin. Gemeinsam fuer [`dome_dice_triggers`] (echte Partie) und die
/// Zusammenfassung der Plattenaktionen im Suchbaum (`net_mcts`, par.3b), damit
/// Baum und Schleife denselben Knoten als Wuerfel-Entscheid erkennen.
/// `last_round = None` oder `Some(4)`: Bestand (alle Plattenrunden).
pub(crate) fn dome_dice_open_state(state: &GameState, last_round: Option<u32>) -> bool {
    (1..crate::state::NUM_ROUNDS).contains(&state.round_number)
        && in_dome_dice_phase(state.round_number, last_round)
        && state.pending_stack_draw.is_empty()
        && state.pending_dome_choice.is_none()
        && state.pending_return_order.is_none()
        && state.pending_moon_order.is_none()
        && state.dome_dice_pin.is_none()
}

/// Plattenaktion im Sinne der Klasse W (F7: Auslage und Stapel gleich).
pub(crate) fn is_dome_plate_action(a: &Action) -> bool {
    matches!(a, Action::ChooseDomeSlot(_) | Action::DrawStackPeek)
}

/// Loest der Entscheid `chosen` der Spielerseite `player` den Wuerfel aus
/// (Bauplan 4.3, F1/F7)? Reine Pruefung auf dem Zustand VOR dem Apply.
/// par.3b: waehlt die Suche an der Wurzel die Sammelkante "Platte legen",
/// liefert sie deren Stellvertreter-Aktion (eine echte Plattenaktion,
/// `net_mcts::build_untried_actions_dice`); sie loest hier aus wie jede
/// andere Plattenaktion. par.5d: nach der Wuerfelphase (`last_round`) loest
/// nichts mehr aus, der Plattenzug der W-Seite ist dann ein normaler Zug.
pub(crate) fn dome_dice_triggers(
    state: &GameState,
    side: usize,
    player: usize,
    chosen: &Action,
    last_round: Option<u32>,
) -> bool {
    player == side && is_dome_plate_action(chosen) && dome_dice_open_state(state, last_round)
}
