//! Diagnose-Zaehler zu den Erzeugungskosten von ST (PREREG_entity_generation_cost.md par.2 Nr. 4).
//!
//! Zwei Zaehler, NUR Zaehlung, keine Wirkung auf das Spiel:
//!
//! * **Dubletten-Anteil (4a):** unter den Abschluessen EINES Tiling-Blatts (Runde 1-4)
//!   der Anteil, dessen Schluessel ([`completion_key`], derselbe wie im
//!   Zustands-Gedaechtnis der Aufzaehlung) schon unter den Abschluessen desselben Blatts
//!   vorkam. Erwartung: nahe 0, weil die Aufzaehlung mit diesem Schluessel selbst
//!   dedupliziert (par.4 KORREKTUR); der Zaehler ist der billige Beleg dafuer.
//! * **Grenzzustand-Wiederkehr (4b):** wie oft derselbe Tiling-Grenzzustand
//!   (`tiling_key` des Besitzers plus Besitzer plus Runde) INNERHALB einer Suche erneut
//!   aufgezaehlt wird. Das Gedaechtnis ist thread-lokal und wird je Suche geleert
//!   ([`begin_search`], aufgerufen aus `with_tiling_leaf_context`); eine Suche laeuft auf
//!   einem Thread.
//!
//! Knopf `MOSAIC_TILING_DUP_STATS=1` (Standard aus). Aus: jede Funktion kehrt nach einem
//! gelesenen `bool` zurueck, ohne Hashing, ohne Zaehlung, ohne Allokation und ohne
//! Zufallszahl. An: ebenfalls keine Zufallszahl; die Zaehler lesen nur.
//! Summen ueber alle Threads in Atomics, Auslesen per [`snapshot_json`], Zuruecksetzen per [`reset`].

use crate::state::GameState;
use crate::tiling_enumeration::{completion_key, CompletionKey};
use crate::tiling_solver::TilingOutcome;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};

/// Index 0..=3 = Runde 1-4, Index 4 = Runde 5.
const SLOTS: usize = 5;
const ZERO: AtomicU64 = AtomicU64::new(0);

static SEARCHES: AtomicU64 = AtomicU64::new(0);
static COMPLETIONS: [AtomicU64; SLOTS] = [ZERO; SLOTS];
static DUPLICATES: [AtomicU64; SLOTS] = [ZERO; SLOTS];
static ENUMERATIONS: [AtomicU64; SLOTS] = [ZERO; SLOTS];
static REPEATS: [AtomicU64; SLOTS] = [ZERO; SLOTS];

thread_local! {
    static SEEN: RefCell<HashSet<u64>> = RefCell::new(HashSet::new());
    /// Test-Override (thread-lokal, ohne Race gegen die `OnceLock`-gecachte Env-Var).
    static OVERRIDE: Cell<Option<bool>> = const { Cell::new(None) };
}

fn enabled_env() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var("MOSAIC_TILING_DUP_STATS").map(|v| v == "1").unwrap_or(false))
}

fn enabled() -> bool {
    OVERRIDE.with(|c| c.get()).unwrap_or_else(enabled_env)
}

fn slot(round: u32) -> Option<usize> {
    (1..=5).contains(&round).then(|| (round - 1) as usize)
}

/// Beginn einer Suche mit ST: leert das Grenzzustands-Gedaechtnis und zaehlt die Suche.
pub fn begin_search() {
    if !enabled() {
        return;
    }
    SEEN.with(|s| s.borrow_mut().clear());
    SEARCHES.fetch_add(1, Ordering::Relaxed);
}

/// Eine Aufzaehlung am Grenzzustand `state` (Besitzer `owner`) beginnt: zaehlt sie und,
/// ob derselbe Grenzzustand in dieser Suche schon aufgezaehlt wurde.
pub fn note_frontier(state: &GameState, owner: usize) {
    if !enabled() {
        return;
    }
    let Some(i) = slot(state.round_number) else { return };
    let h = crate::tiling_solver::tiling_key_hash(&state.players[owner], owner, state.round_number);
    let repeat = SEEN.with(|s| !s.borrow_mut().insert(h));
    ENUMERATIONS[i].fetch_add(1, Ordering::Relaxed);
    if repeat {
        REPEATS[i].fetch_add(1, Ordering::Relaxed);
    }
}

/// Die Abschluesse EINES Blatts liegen vor: zaehlt sie und die Dubletten darunter.
pub fn note_completions(completions: &[TilingOutcome], owner: usize, round: u32) {
    if !enabled() {
        return;
    }
    let Some(i) = slot(round) else { return };
    let keys: Vec<CompletionKey> = completions.iter().map(|c| completion_key(&c.final_state, owner)).collect();
    let (total, dups) = count_duplicates(keys);
    COMPLETIONS[i].fetch_add(total, Ordering::Relaxed);
    DUPLICATES[i].fetch_add(dups, Ordering::Relaxed);
}

/// (Anzahl, davon Wiederholungen eines schon gesehenen Elements).
fn count_duplicates<K: std::hash::Hash + Eq>(keys: impl IntoIterator<Item = K>) -> (u64, u64) {
    let mut seen: HashSet<K> = HashSet::new();
    let (mut total, mut dups) = (0u64, 0u64);
    for k in keys {
        total += 1;
        if !seen.insert(k) {
            dups += 1;
        }
    }
    (total, dups)
}

fn load(a: &[AtomicU64; SLOTS]) -> Vec<u64> {
    a.iter().map(|x| x.load(Ordering::Relaxed)).collect()
}

/// Summen als JSON. Je Feld ein Array ueber Runde 1-5; Dubletten gibt es nur in Runde 1-4
/// (Runde 5 bewertet einen Abschluss, die Aufzaehlung wird dort nicht gezaehlt).
/// `enabled` zeigt den Knopf; ohne ihn stehen ueberall Nullen.
pub fn snapshot_json() -> String {
    let c = load(&COMPLETIONS);
    let d = load(&DUPLICATES);
    let e = load(&ENUMERATIONS);
    let r = load(&REPEATS);
    let sum = |v: &[u64]| v.iter().sum::<u64>();
    format!(
        "{{\"enabled\":{},\"searches\":{},\"completions_total\":{},\"duplicates_total\":{},\
         \"enumerations_total\":{},\"repeats_total\":{},\"completions_by_round\":{:?},\
         \"duplicates_by_round\":{:?},\"enumerations_by_round\":{:?},\"repeats_by_round\":{:?}}}",
        enabled(),
        SEARCHES.load(Ordering::Relaxed),
        sum(&c),
        sum(&d),
        sum(&e),
        sum(&r),
        c,
        d,
        e,
        r
    )
}

pub fn reset() {
    SEARCHES.store(0, Ordering::Relaxed);
    for a in [&COMPLETIONS, &DUPLICATES, &ENUMERATIONS, &REPEATS] {
        for x in a.iter() {
            x.store(0, Ordering::Relaxed);
        }
    }
    SEEN.with(|s| s.borrow_mut().clear());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{setup_new_game, Phase};
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    use std::sync::Mutex;

    /// Die Zaehler sind global; Tests, die `reset()` rufen, laufen darum nacheinander.
    static GLOBAL_COUNTERS: Mutex<()> = Mutex::new(());

    #[test]
    fn duplicates_counted_within_one_set() {
        assert_eq!(count_duplicates([1, 2, 1, 3, 2, 1]), (6, 3));
        assert_eq!(count_duplicates(Vec::<u8>::new()), (0, 0));
        assert_eq!(count_duplicates([7, 8, 9]), (3, 0));
    }

    #[test]
    fn off_counts_nothing_and_on_scopes_repeats_per_search() {
        let _guard = GLOBAL_COUNTERS.lock().unwrap_or_else(|e| e.into_inner());
        let mut rng = StdRng::seed_from_u64(7);
        let mut state = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
        state.phase = Phase::Tiling;
        state.round_number = 2;
        // Knopf aus: nichts.
        OVERRIDE.with(|c| c.set(Some(false)));
        reset();
        begin_search();
        note_frontier(&state, 0);
        assert!(snapshot_json().contains("\"searches\":0"));
        assert!(snapshot_json().contains("\"enumerations_total\":0"));
        // An: derselbe Grenzzustand zweimal in einer Suche = 1 Wiederholung, neue Suche = Gedaechtnis leer.
        OVERRIDE.with(|c| c.set(Some(true)));
        reset();
        begin_search();
        note_frontier(&state, 0);
        note_frontier(&state, 0);
        note_frontier(&state, 1); // anderer Besitzer = anderer Schluessel
        begin_search();
        note_frontier(&state, 0);
        let j = snapshot_json();
        assert!(j.contains("\"searches\":2"), "{j}");
        assert!(j.contains("\"enumerations_total\":4"), "{j}");
        assert!(j.contains("\"repeats_total\":1"), "{j}");
        OVERRIDE.with(|c| c.set(None));
        reset();
    }

    #[test]
    fn enumeration_completions_have_no_duplicates_by_construction() {
        let _guard = GLOBAL_COUNTERS.lock().unwrap_or_else(|e| e.into_inner());
        let mut rng = StdRng::seed_from_u64(11);
        let mut state = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
        state.phase = Phase::Tiling;
        state.round_number = 1;
        let en = crate::tiling_enumeration::enumerate_tiling_completions(&state, 0);
        assert!(!en.completions.is_empty());
        OVERRIDE.with(|c| c.set(Some(true)));
        reset();
        note_completions(&en.completions, 0, 1);
        let j = snapshot_json();
        assert!(j.contains(&format!("\"completions_total\":{}", en.completions.len())), "{j}");
        assert!(j.contains("\"duplicates_total\":0"), "{j}");
        OVERRIDE.with(|c| c.set(None));
        reset();
    }
}
