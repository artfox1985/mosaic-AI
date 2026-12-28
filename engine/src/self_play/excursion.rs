//! Exkursions-Partien: Gate, Zweig, KL-Gewicht und Neumischen der verdeckten Welt (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Distinguisher fuer den Ausflug-Strom (Bernoulli-Gate UND Reservoir-Zuege).
/// EIGENER Wert, nicht `DEVIATE_SEED_DISTINGUISHER`: Weg B und Weg C sind
/// unabhaengige Knoepfe und koennen gleichzeitig aktiv sein, ihre
/// Zufallsstroeme duerfen sich deshalb nicht ueberschneiden.
pub(super) const EXCURSION_SEED_DISTINGUISHER: u64 = 0xE7CB_5104_5EED_C0DE;

/// Reservierter Zaehlerwert fuer die Ableitung des Ausflug-EIGENEN
/// `game_seed` aus dem `per_game_seed` der Hauptpartie (`run_net_self_play`s
/// `play`-Abschluss) -- kollidiert nicht mit dem Bernoulli-Gate (Zaehler `0`)
/// oder den Reservoir-Zuegen je Halbzug (Zaehler = `move_number`, bleibt
/// weit unter diesem Wert -- realistische Partien haben < 200 Halbzuege).
pub(super) const EXCURSION_GAME_SEED_COUNTER: u64 = u64::MAX;

/// Gueltigkeitspruefung von `MOSAIC_EXCURSION_PROB` -- `None` = ungueltig.
/// Eigene reine Funktion (gleiches Muster wie `sanitize_deviate_prob`), damit
/// die Pruefung isoliert testbar bleibt.
fn sanitize_excursion_prob(raw: f64) -> Option<f64> {
    (0.0..=1.0).contains(&raw).then_some(raw)
}

/// Wahrscheinlichkeit je Partie, dass ueberhaupt ein Ausflug entsteht
/// (`MOSAIC_EXCURSION_PROB`). Default `0.0` = AUS = byte-identisches
/// Bestandsverhalten -- bei `0.0` wird KEINE einzige Zufallszahl gezogen und
/// KEIN Zustand geklont (siehe `excursion_gate`s Fruehausstieg). Ausserhalb
/// `[0,1]` -> Default mit EINMALIGER Warnung (OnceLock).
pub(super) fn excursion_prob() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let raw = crate::net_mcts::read_f64_env("MOSAIC_EXCURSION_PROB", 0.0);
        sanitize_excursion_prob(raw).unwrap_or_else(|| {
            eprintln!(
                "⚠️  MOSAIC_EXCURSION_PROB={raw} liegt nicht in [0,1] -- Ausflug bleibt AUS (0.0)."
            );
            0.0
        })
    })
}

/// Halbzug, an dem der Ausflug seine EINE erzwungene Abweichung setzt --
/// sein ERSTER (`move_number` beginnt bei JEDEM `unified_game_loop`-Aufruf
/// bei 1, auch mit `start_state`, siehe `GameLoopConfig::deviate_net`-Doku).
///
/// Warum genau hier (Nutzer-Auftrag 2026-09-07): der Zweck des Ausflugs ist
/// ein UNVERZERRTES Wertziel fuer die abgewichene Stellung (par.9a/par.17).
/// Jeder GESAMPELTE Halbzug nach der Abzweigung verzerrt genau das -- die
/// abgeloeste Fassung sampelte zwoelf Halbzuege (Default ihres eigenen
/// tau-Knopfs: ungemessen, nur aus einer KataGo-Analogie) und hat damit dem
/// Wertziel zwoelf Zufallszuege beigemischt. Neu: EINE Abweichung, danach
/// bestes Spiel.
pub(super) const EXCURSION_DEVIATION_MOVE: u64 = 1;

/// Umschaltpunkt, den der Ausflug seinem eigenen `NetSelfPlayAgent` als
/// `tau_argmax_override` mitgibt: ab seinem ERSTEN Halbzug argmax statt
/// Sampling (`net_drafting_policy`s Guard ist `move_number >= n`).
///
/// EIGENE Konstante neben [`EXCURSION_DEVIATION_MOVE`], obwohl beide `1`
/// sind: die eine sagt, WO abgewichen wird, die andere, ab wann NICHT MEHR
/// gesampelt wird. Zusammen ergeben sie die beauftragte Bauform "einmal
/// abweichen, danach greedy bis zum echten Partieende".
///
/// Ersetzt den frueheren Ausflug-tau-Knopf (ersatzlos entfallen, Name im
/// Registry-Eintrag von `MOSAIC_EXCURSION_PROB`). Der
/// Umschaltpunkt ist damit KEIN Knopf mehr, sondern folgt aus dem Zweck;
/// unabhaengig vom globalen `MOSAIC_TAU_ARGMAX_FROM_MOVE` (Weg A, wirkt auf
/// die HAUPTPARTIE) bleibt er wie zuvor.
const EXCURSION_TAU_ARGMAX_FROM_MOVE: usize = 1;

/// Reservierter Zaehlerwert fuer den Zufallsstrom der ERZWUNGENEN
/// Ausflug-Abweichung (Kandidatenziehung in [`deviation_best_action`]).
///
/// Eigener Zaehler, weil der Ausflug im Ausflug-Strom
/// ([`EXCURSION_SEED_DISTINGUISHER`]) sonst mit dem Reservoir-Zug desselben
/// Halbzugs kollidierte (Zaehler = `move_number`, der erzwungene Halbzug ist
/// die 1): zwei verschiedene Ziehungen aus bit-gleichem Seed. Kollidiert
/// auch nicht mit [`EXCURSION_GAME_SEED_COUNTER`] (`u64::MAX`).
pub(super) const EXCURSION_DEVIATION_COUNTER: u64 = u64::MAX - 1;

/// Weg B: `tau_argmax_override` fuer den Ausflug-eigenen
/// `NetSelfPlayAgent`. `true` (nur der Ausflug-Aufruf in
/// `run_net_self_play`) -> ab Halbzug 1 argmax; `false` (alle uebrigen
/// Aufrufer) -> `None` und damit byte-identisches Bestandsverhalten (das
/// globale `MOSAIC_TAU_ARGMAX_FROM_MOVE` entscheidet weiter allein).
/// Eigene Funktion, damit die Verdrahtung ohne Netz und ohne Partie
/// testbar ist.
pub(super) fn excursion_tau_argmax_override(is_excursion: bool) -> Option<usize> {
    is_excursion.then_some(EXCURSION_TAU_ARGMAX_FROM_MOVE)
}

/// Weg B: greift an DIESEM Halbzug die erzwungene Ausflug-Abweichung?
/// Genau einmal je Ausflug (`move_number == `[`EXCURSION_DEVIATION_MOVE`]),
/// nie in der Hauptpartie. Eigene Funktion aus demselben Grund wie
/// [`excursion_tau_argmax_override`].
pub(super) fn excursion_deviates_here(is_excursion: bool, move_number: u64) -> bool {
    is_excursion && move_number == EXCURSION_DEVIATION_MOVE
}

/// Gemessenes Rundenprofil `w_e(r)` aus der Verlaesslichkeit des Value-Kopfs je
/// Runde (`PREREG_geometric_envelope.md` par.8.5, Traeger `v23-b01_brierbest`,
/// `evaluations/artifacts/value_head_reliability_by_round.json`):
/// `w_e(r) = (rho(5) - rho(r)) / (rho(5) - rho(1))`, Runde 5 immer 0.
pub(super) const EXCURSION_ROUND_PROFILE_DEFAULT: [f64; 5] = [1.0, 0.92, 0.67, 0.33, 0.0];

/// `w_e(runde)` aus dem Profil: Index `runde - 1`, Runde 0 wie Runde 1,
/// Runden >= 5 lesen den letzten Eintrag.
pub(super) fn round_profile_weight(profile: &[f64; 5], round: u32) -> f64 {
    let idx = (round.max(1) as usize - 1).min(4);
    profile[idx]
}

/// Rundenprofil der Abzweig-Gewichte (`MOSAIC_EXCURSION_PROFILE`, Default
/// [`EXCURSION_ROUND_PROFILE_DEFAULT`]): fuenf Kommazahlen, Runde 1..5. Es
/// gewichtet die Reservoir-Abzweigstelle (par.8.5: die Verlaesslichkeit des
/// Value-Kopfs je Runde ist genau die Groesse, die hier "wo braucht das
/// Training mehr Daten" beantworten soll).
pub(super) fn excursion_profile_env() -> [f64; 5] {
    static CELL: std::sync::OnceLock<[f64; 5]> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let Ok(raw) = std::env::var("MOSAIC_EXCURSION_PROFILE") else {
            return EXCURSION_ROUND_PROFILE_DEFAULT;
        };
        let parsed: Vec<f64> = raw.split(',').filter_map(|s| s.trim().parse::<f64>().ok()).collect();
        if parsed.len() == 5 && raw.split(',').count() == 5 && parsed.iter().all(|v| v.is_finite()) {
            let mut out = [0.0; 5];
            out.copy_from_slice(&parsed);
            return out;
        }
        eprintln!(
            "⚠️  MOSAIC_EXCURSION_PROFILE={raw:?} ignoriert -- erwartet genau 5 Kommazahlen \
             (Runde 1..5); Default {:?} gilt.",
            EXCURSION_ROUND_PROFILE_DEFAULT
        );
        EXCURSION_ROUND_PROFILE_DEFAULT
    })
}

/// Weg B (par.9f): ob DIESE Partie per Bernoulli einen Ausflug bekommt.
/// `prob <= 0.0` (Default): `false` OHNE jede Ziehung -- exakt derselbe
/// Fruehausstieg wie [`deviation_site`] (Determinismus-Vorgabe: bei
/// `MOSAIC_EXCURSION_PROB=0` bleibt der Partie-RNG UND jeder abgeleitete
/// Strom vollstaendig unberuehrt). Eigener, aus `game_seed` abgeleiteter
/// Strom, Zaehler `0` -- der Zaehler der Reservoir-Zuege ist `move_number`
/// und faengt bei 1 an, die 0 ist also frei (gleiches Muster wie
/// `deviation_site`).
pub(super) fn excursion_gate(game_seed: u64) -> bool {
    let prob = excursion_prob();
    if !(prob > 0.0) {
        return false;
    }
    let mut rng = StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
        game_seed ^ EXCURSION_SEED_DISTINGUISHER,
        0,
    ));
    rng.random::<f64>() < prob
}

// ── Weg B: Abzweig nach der Policy-Diskrepanz (PREREG_targeted_branching.md par.7) ──
//
// Nutzer 2026-09-27 ("Mach die policy Diskrepanz", "Ja aendere das"): das
// Reservoir-Gewicht der Abzweigstelle wird bei `MOSAIC_EXCURSION_KL_WEIGHT=1`
// Rundenprofil x `KL(Ziel || Prior)` statt Rundenprofil x Aktionszahl. Die
// Aktionszahl FAELLT dann weg (par.7: beides zu multiplizieren bevorzugte
// Stellen mit vielen Zuegen doppelt). Vortest: par.6a, Policy-Diskrepanz
// A +0,0292.
//
// Definition wie im Vortest-Werkzeug `tools/probes/targeted_branching_pretest.py`
// (dort `flush_buf`): Ziel = completed-Q-Politik des Records, nach Aktions-ID
// zusammengefasst und normiert; Prior = Softmax der Netz-Logits auf denselben
// IDs; `KL = sum_{t>0} t * (ln max(t, 1e-12) - ln max(p, 1e-12))`. Beide
// Groessen liegen in der Suche ohnehin vor (`net_mcts::
// net_root_child_stats_policy_and_prior`), keine zweite Netzauswertung.
//
// KEINE neue Zufallsstelle: das Gewicht aendert nur, WELCHE Stelle das
// bestehende Reservoir zieht (derselbe Strom `EXCURSION_SEED_DISTINGUISHER`,
// Zaehler `move_number`); `docs/architecture_reference.md` bleibt unberuehrt.
//
// DEFAULT AUS = BYTE-IDENTISCH: `excursion_branch_weight` rechnet bei Knopf 0
// exakt den Bestandsausdruck `round_profile_weight(..) * actions.len() as f64`, die
// Diskrepanz wird gar nicht berechnet (`net_drafting_policy_with_fallback_flag`),
// und `branch_kl` bleibt `None` (kein Record-Feld).

/// Ausflug-Abzweigstelle samt der Policy-Diskrepanz an ihr. Inhalt der
/// Reservoir-Zelle (`GameLoopConfig::excursion_branch`).
pub(super) struct ExcursionBranch {
    /// "Stellung A": der Zustand VOR der Wahl an der Abzweigstelle.
    pub(super) state: GameState,
    /// `KL(Ziel || Prior)` an der Abzweigstelle der HAUPTPARTIE -- genau der
    /// Wert, mit dem das Reservoir gewichtet hat. `Some` nur bei
    /// `MOSAIC_EXCURSION_KL_WEIGHT=1`; landet als Record-Feld `branch_kl` am
    /// ersten Record des Ausflugs ([`stamp_branch_kl`]).
    pub(super) branch_kl: Option<f64>,
    /// K3 (`PREREG_entity_deviation_excursion_benefit.md` par.9): die
    /// Abzweigstelle in der HAUPTPARTIE, fuer `excursion_branch` auf den
    /// Ausflugs-Records. Einheiten wie [`DeviationSite`].
    pub(super) site: BranchSite,
    /// Index des Hauptpartie-Records an der Abzweigstelle in der
    /// UNGEFILTERTEN Record-Liste der Schleife (Ziel von
    /// `excursion_branch_site`; Stempel in `unified_game_loop` vor einem
    /// Seitenfilter).
    pub(super) record_index: usize,
}

/// Stelle eines Halbzugs in der Partie (K3, par.9). `move_number`: 1-basiert,
/// nur echte Drafting-Entscheide, beide Spieler zusammen; `round_index`:
/// Drafting-Entscheid innerhalb der Runde, 1-basiert, beide Spieler.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BranchSite {
    pub(super) move_number: u64,
    pub(super) round: u32,
    pub(super) round_index: u64,
}

/// K3 (par.9): eine WIRKLICH gespielte Abweichung (Weg C oder die erzwungene
/// des Ausflugs). `record_index` = Zahl der Records VOR dem abweichenden
/// Entscheid, also der Index seines eigenen Records.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DeviationSite {
    pub(super) source: &'static str,
    pub(super) site: BranchSite,
    pub(super) player: usize,
    pub(super) record_index: usize,
    /// Zahl der Neuziehungen der Weg-C-Stelle (`MOSAIC_DEVIATE_MIN_LEGAL`);
    /// `None` bei Knopf aus und beim Ausflug, dann fehlt das Feld im Record
    /// (Bestand byte-gleich).
    pub(super) redraws: Option<u32>,
}

/// Record-Feld `deviation` fuer den Record mit Index `i` (K3, par.9). `rel`:
/// -1 vor dem abweichenden Entscheid, 0 sein Record, +1 danach.
pub(super) fn deviation_field(dev: &DeviationSite, i: usize) -> Value {
    let rel: i64 = match i.cmp(&dev.record_index) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    };
    let mut v = json!({
        "source": dev.source,
        "move": dev.site.move_number,
        "round": dev.site.round,
        "index": dev.site.round_index,
        "player": dev.player,
        "rel": rel,
    });
    if let Some(n) = dev.redraws {
        v["redraws"] = json!(n);
    }
    v
}

/// Record-Feld `excursion_branch` auf JEDEM Record einer Ausflugspartie (K3,
/// par.9): die Abzweigstelle in der Hauptpartie.
pub(super) fn stamp_excursion_branch(steps: &mut [Value], main_game_id: &str, site: BranchSite) {
    let v = json!({
        "main_game_id": main_game_id,
        "move": site.move_number,
        "round": site.round,
        "index": site.round_index,
    });
    for s in steps.iter_mut() {
        if let Value::Object(m) = s {
            m.insert("excursion_branch".into(), v.clone());
        }
    }
}

/// Gueltigkeitspruefung von `MOSAIC_EXCURSION_KL_WEIGHT`: `0` -> aus, `1` ->
/// an, alles andere ungueltig (`None`). Kein Mischfaktor: par.7 registriert
/// genau die zwei Gewichte "Profil x Aktionszahl" und "Profil x KL".
pub(super) fn sanitize_excursion_kl_weight(raw: f64) -> Option<bool> {
    if raw == 0.0 {
        Some(false)
    } else if raw == 1.0 {
        Some(true)
    } else {
        None
    }
}

/// `MOSAIC_EXCURSION_KL_WEIGHT` (PREREG_targeted_branching.md par.7): `1` =
/// Abzweig-Gewicht Rundenprofil x Policy-Diskrepanz, `0`/ungesetzt = Bestand
/// (Rundenprofil x Aktionszahl). Ungueltig (nicht parsbar oder weder 0 noch
/// 1) -> AUS mit EINMALIGER Warnung. Prozessweit gecacht (OnceLock), Variable
/// VOR dem ersten Lesen setzen.
pub(crate) fn excursion_kl_weight_enabled() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let Ok(raw) = std::env::var("MOSAIC_EXCURSION_KL_WEIGHT") else {
            return false;
        };
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return false;
        }
        match trimmed.parse::<f64>().ok().and_then(sanitize_excursion_kl_weight) {
            Some(on) => on,
            None => {
                eprintln!(
                    "⚠️  MOSAIC_EXCURSION_KL_WEIGHT={raw:?} ignoriert -- erwartet 0 oder 1; \
                     Abzweig-Gewicht bleibt Rundenprofil x Aktionszahl."
                );
                false
            }
        }
    })
}

/// Epsilon gegen `ln(0)` -- derselbe Wert wie `np.clip(.., 1e-12, None)` im
/// Vortest-Werkzeug.
const POLICY_KL_EPS: f64 = 1e-12;

/// `KL(Ziel || Prior)` ueber bereits nach Aktions-ID zusammengefasste Paare
/// `(Ziel-Masse, Prior-Masse)`. Beide Seiten werden hier auf Summe 1
/// normiert (wie `t = t / t.sum()` und die Softmax im Werkzeug). `None` bei
/// weniger als zwei IDs (das Werkzeug laesst solche Zustaende aus), bei
/// nicht positiver Summe einer Seite oder nicht endlichem Ergebnis. Das
/// Ergebnis ist auf `>= 0` geklemmt (mathematisch ist KL >= 0; nur das
/// Epsilon-Klemmen und Rundung koennten es minimal darunter druecken).
pub(super) fn policy_kl_from_grouped(pairs: &[(f64, f64)]) -> Option<f64> {
    if pairs.len() < 2 {
        return None;
    }
    let target_sum: f64 = pairs.iter().map(|&(t, _)| t).sum();
    let prior_sum: f64 = pairs.iter().map(|&(_, p)| p).sum();
    if !(target_sum > 0.0) || !(prior_sum > 0.0) {
        return None;
    }
    let mut kl = 0.0f64;
    for &(t_raw, p_raw) in pairs {
        let t = t_raw / target_sum;
        if t > 0.0 {
            let p = p_raw / prior_sum;
            kl += t * (t.max(POLICY_KL_EPS).ln() - p.max(POLICY_KL_EPS).ln());
        }
    }
    kl.is_finite().then_some(kl.max(0.0))
}

/// Policy-Diskrepanz an der Wurzel einer Suche: `policy` (completed-Q-Ziel)
/// und `prior` sind 1:1 per Index gepaart (`net_mcts::
/// net_root_child_stats_policy_and_prior`, beide ueber `children ∪ untried`).
/// Fasst beide nach Aktions-ID zusammen ([`action_to_id_direct`], dieselbe ID
/// wie `features::action_to_id` im Werkzeug -- Mondstein-Varianten teilen
/// eine ID) und rechnet [`policy_kl_from_grouped`]. `None`, wenn die Paarung
/// nicht passt (Laenge oder Aktion je Index) -- dann lieber kein Gewicht als
/// ein falsch gepaartes.
pub(super) fn policy_kl_by_id(state: &GameState, policy: &[(Action, f64)], prior: &[(Action, f64)]) -> Option<f64> {
    if policy.is_empty() || policy.len() != prior.len() {
        return None;
    }
    // BTreeMap: feste Summationsreihenfolge je ID, das Ergebnis ist damit
    // unabhaengig von der Kandidatenreihenfolge im Baum reproduzierbar.
    let mut by_id: std::collections::BTreeMap<usize, (f64, f64)> = std::collections::BTreeMap::new();
    for ((a_t, t), (a_p, p)) in policy.iter().zip(prior.iter()) {
        if a_t != a_p {
            return None;
        }
        let entry = by_id.entry(action_to_id_direct(state, a_t)).or_insert((0.0, 0.0));
        entry.0 += *t;
        entry.1 += *p;
    }
    let pairs: Vec<(f64, f64)> = by_id.into_values().collect();
    policy_kl_from_grouped(&pairs)
}

/// Reservoir-Gewicht EINES Halbzugs fuer die Ausflug-Abzweigstelle.
/// `kl_mode == false` (Default): EXAKT der Bestandsausdruck
/// `round_profile_weight(profile, round) * n_actions as f64` -- gleiche Operanden,
/// gleiche Reihenfolge, bitgleiches Ergebnis. `kl_mode == true`:
/// `round_profile_weight(profile, round) * kl`; ohne gueltige Diskrepanz (keine
/// echte Suche: eine legale Aktion, Rueckfall, Runde-5-Loeser) oder bei
/// `kl <= 0` Gewicht `0.0` -- `reservoir_step` zieht dann keine Zufallszahl,
/// dieselbe strukturelle Sperre wie Runde 5 im Default-Profil.
pub(super) fn excursion_branch_weight(
    profile: &[f64; 5],
    round: u32,
    n_actions: usize,
    kl_mode: bool,
    policy_kl: Option<f64>,
) -> f64 {
    if !kl_mode {
        return round_profile_weight(profile, round) * n_actions as f64;
    }
    match policy_kl {
        Some(kl) if kl.is_finite() && kl > 0.0 => round_profile_weight(profile, round) * kl,
        _ => 0.0,
    }
}

/// Record-Feld `branch_kl` (Muster `fallback_random_action_field`): `Some`
/// nur bei gesetzter Diskrepanz, sonst `None` = kein Feld.
fn branch_kl_field(branch_kl: Option<f64>) -> Option<Value> {
    branch_kl.map(|kl| json!(kl))
}

/// Setzt `branch_kl` auf den ABZWEIG-Record des Ausflugs: den ersten Record
/// seiner Partie. Der Ausflug startet in der geklonten Drafting-Stellung
/// (`start_state`, Startsetzung erledigt), sein erster Record ist also der
/// Halbzug-1-Record an genau dieser Stellung. Bei `None` (Knopf aus) kein
/// Zugriff, die Records bleiben byte-identisch.
pub(super) fn stamp_branch_kl(steps: &mut [Value], branch_kl: Option<f64>) {
    let Some(v) = branch_kl_field(branch_kl) else { return };
    if let Some(Value::Object(m)) = steps.first_mut() {
        m.insert("branch_kl".into(), v);
    }
}

// ── #14: der Ausflug erbt die verdeckte Welt nicht mehr ──────────────────────
//
// ANLASS (`evaluations/review/code_review_2026-09-26_verification.md` #14,
// Nutzer-Entscheid "Takte es ein"): der Ausflug startet als roher Klon der
// Abzweigstellung (`unified_game_loop`, `cell.set(Some(game.state.clone()))`).
// Beutelreihenfolge, unbekannter Teil des Kuppelstapels und verdeckte
// Bonuschips sind damit dieselben wie in der Hauptpartie: `Bag::draw` nimmt
// ohne RNG vom Anfang (supply.rs), erst eine Turm-Nachfuellung mischt. Haupt-
// und Ausflugspartie teilen so die verdeckte ZUKUNFT, nicht nur den Vorlauf --
// ihre Wertziele sind staerker gekoppelt, als der gemeinsame Vorlauf erklaert.
//
// FIX (Knopf `MOSAIC_EXCURSION_RESHUFFLE`, Default aus): am Abzweig wird mit
// dem Ausflug-RNG (`ex_rng`) neu gemischt, was KEINER der beiden Spieler kennt.
// Welche Sicht: "niemand weiss es", NICHT die eines Spielers. Darum ist
// `state::determinize_dome_pool` nicht der passende Baustein -- er kennt nur
// "Sicht von Spieler v" (fremde Bloecke seit K8 typtreu neu gezogen) oder
// `None` (auch der eigene Block wird permutiert). Beides wuerde Reihenfolgen
// vernichten, die ein Spieler rechtmaessig kennt. Die Chip-Mischung in
// `net_mcts::determinize_hidden_information_for` ist betrachterunabhaengig
// und passt inhaltlich; sie ist aber privat (und an die Stapel-Sicht eines
// Betrachters gekoppelt), darum hier als kleiner eigener Baustein
// nachgebildet (gleiche Logik, gelesen, nicht geaendert).
//
// Was gemischt wird:
//   * `bag.tiles` komplett (die Reihenfolge kennt niemand; die Farbzaehler
//     sind oeffentlich und bleiben, weil nur permutiert wird);
//   * das unbekannte Praefix des Kuppelstapels (`dome_pool_unknown_prefix_len`);
//     der TYP der obersten Platte ist oeffentlich (P.10,
//     `dome_stack_top_type`) und wird wiederhergestellt
//     (`state::condition_top_plate_type`, seit K9 gleichverteilt unter dem
//     Typ mit Neumischung des Rests; RNG nur, wenn der Typ nicht schon passt);
//   * die verdeckten Bonuschips: Pool plus alle unaufgedeckten Fabrik-Chips,
//     gemeinsam gemischt und auf dieselben Plaetze verteilt.
// Was bleibt:
//   * JEDER bekannte Rueckgabeblock (`dome_pool_known_blocks`) samt
//     Reihenfolge: sein Rueckleger hat sie gewaehlt und kennt sie, die Menge
//     und Lage kennen beide. Auch bei `MOSAIC_DOME_POOL_KNOWLEDGE=0` -- jener
//     Knopf steuert, was die SUCHE beachtet; physisch gewusst ist der Block
//     trotzdem;
//   * aufgedeckte Fabrik-Chips, Turm, Auslage, Fabriken, Bretter, offene
//     Wahlen (`pending_*`, z. B. bereits gezogene Stapelplatten) -- alles
//     oeffentlich oder schon in der Hand eines Spielers.
//
// DEFAULT AUS = BYTE-IDENTISCH: ohne Knopf wird die Funktion nicht
// aufgerufen, `ex_rng` bleibt unberuehrt.

/// `MOSAIC_EXCURSION_RESHUFFLE`: `"1"` schaltet die Neumischung am Abzweig
/// ein, `"0"`/leer/ungesetzt aus, alles andere aus mit Warnung ([`read_flag01_env`],
/// Code-Review 2026-10-02 Befund 21; vorher schaltete JEDER nicht-leere Wert
/// ausser `"0"` ein, auch `"false"`). Default aus. Prozessweit gecacht
/// (OnceLock), Variable VOR dem ersten Lesen setzen.
pub(crate) fn excursion_reshuffle_enabled() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_flag01_env("MOSAIC_EXCURSION_RESHUFFLE", false))
}

// ── Blatt-Stichprobe der Suche (PREREG_entity_value_metric_validation.md
// par.7f, Stufe 2) ────────────────────────────────────────────────────────────
//
// Schalter `MOSAIC_LEAF_SAMPLE_K` (self_play.py `--leaf-sample-k`, Default 0 =
// aus): je Partie ein Reservoir von k Suchblaettern
// (`net_mcts::leaf_sampler_install`), nach der Hauptpartie jedes Blatt mit
// neu gemischter verdeckter Welt zu Ende gespielt, je Blatt EIN schlanker
// Record (`leaf_sample_record`). Die Blatt-Records gehen NICHT in den
// Partie-Strom, sondern als ein Diagnose-Objekt `leaf_sample_records` ans
// Ende der Rueckgabe; self_play.py schreibt sie in `data/leafsample/leafsample_*.pkl`.
// Bei 0 wird nichts abgeleitet, nichts installiert, kein Feld geschrieben.

/// Mischt am Ausflug-Abzweig alles neu, was KEIN Spieler kennt (siehe
/// Abschnittskopf #14). Reihenfolge der Ziehungen: Beutel, Stapel-Praefix,
/// Chips -- fest, damit der Ausflug je `excursion_seed` reproduzierbar bleibt.
pub(super) fn reshuffle_hidden_world_for_excursion<R: Rng + ?Sized>(state: &mut GameState, rng: &mut R) {
    // (1) Beutel.
    state.bag.tiles.shuffle(rng);

    // (2) Unbekanntes Praefix des Kuppelstapels; die bekannten Bloecke dahinter
    // bleiben woertlich stehen.
    let prefix_len = state.dome_pool_unknown_prefix_len().min(state.dome_tile_pool.len());
    if prefix_len > 1 {
        let top_special_before = state.dome_tile_pool.first().map(|t| t.is_special_type());
        state.dome_tile_pool[..prefix_len].shuffle(rng);
        if let Some(want_special) = top_special_before {
            // Nur im Praefix: die Blockgrenzen bleiben unberuehrt, und weil
            // das Praefix nur permutiert wurde, gibt es dort immer eine
            // typgleiche Platte. K9: gleichverteilt unter dem Typ, Rest neu
            // gemischt (`state::condition_top_plate_type`).
            crate::state::condition_top_plate_type(state, want_special, prefix_len, rng);
        }
    }

    // (3) Verdeckte Bonuschips: Pool und unaufgedeckte Fabrik-Chips gemeinsam.
    let orig_pool_len = state.bonus_chip_pool.len();
    let mut hidden_chips: Vec<crate::dome::BonusChip> = state.bonus_chip_pool.drain(..).collect();
    let unrevealed_idxs: Vec<usize> = state
        .factories
        .iter()
        .enumerate()
        .filter(|(_, f)| f.bonus_chip.is_some() && !f.bonus_chip_revealed)
        .map(|(i, _)| i)
        .collect();
    for &idx in &unrevealed_idxs {
        if let Some(chip) = state.factories[idx].bonus_chip.take() {
            hidden_chips.push(chip);
        }
    }
    hidden_chips.shuffle(rng);
    let for_factories = hidden_chips.split_off(orig_pool_len.min(hidden_chips.len()));
    state.bonus_chip_pool = hidden_chips;
    for (idx, chip) in unrevealed_idxs.into_iter().zip(for_factories) {
        state.factories[idx].bonus_chip = Some(chip);
    }
}

#[cfg(test)]
mod round_profile_tests {
    use super::*;

    #[test]
    fn round_profile_weight_reads_round_index_and_pins_round_five_to_last_entry() {
        let p = EXCURSION_ROUND_PROFILE_DEFAULT;
        assert_eq!(round_profile_weight(&p, 1), 1.0);
        assert_eq!(round_profile_weight(&p, 2), 0.92);
        assert_eq!(round_profile_weight(&p, 4), 0.33);
        assert_eq!(round_profile_weight(&p, 5), 0.0);
        assert_eq!(round_profile_weight(&p, 7), 0.0, "jenseits Runde 5 wie Runde 5");
        assert_eq!(round_profile_weight(&p, 0), 1.0, "Runde 0 wie Runde 1");
    }
}
