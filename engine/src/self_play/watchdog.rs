//! Watchdog-Ausführung und Abbruchzähler des Netz-Self-Plays (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Zusätzliche Sicherheitsmarge (über `net_game_timeout_secs +
/// EXTRA_GAME_TIMEOUT_SECS` hinaus) für den präemptiven Thread-Watchdog
/// unten -- gibt dem KOOPERATIVEN Timeout in `play_net_self_play_game`
/// (dessen eigener `guard`/`t_start.elapsed()`-Check) immer zuerst die
/// Chance, sauber mit einem `completed: false`-Teilresultat zurückzukehren
/// (besser als ein komplett leeres Ergebnis).
pub(super) const WATCHDOG_MARGIN_SECS: u64 = 60;

/// Führt `f` mit einer HARTEN Wallclock-Deadline aus, präemptiv statt
/// kooperativ: `f` läuft in einem eigenen OS-Thread; überschreitet es
/// `deadline`, wartet der Aufrufer NICHT weiter -- er bekommt `None` und
/// macht sofort mit dem nächsten Spiel weiter.
///
/// Hintergrund (Root-Cause-Fix 2026-07-22, siehe `fill_large_factory` in
/// state.rs): `play_net_self_play_game`s eigener Hänger-Schutz
/// (`guard`/`t_start.elapsed()` in dessen Zug-Schleife) ist rein
/// KOOPERATIV -- er wird nur ZWISCHEN zwei Zügen geprüft. Hängt ein
/// EINZELNER Zug in einer tiefer liegenden, unbegrenzten Schleife (wie es
/// bei `fill_large_factory` der Fall war, aufgerufen aus
/// `setup_new_round`/`next_round` beim Rundenübergang, oder ebenso aus
/// `round_transition_deep::bootstrap_value_after_rounds`s Sampling), kommt
/// die Zug-Schleife nie wieder zu ihrer eigenen Deadline-Prüfung zurück --
/// der kooperative Timeout greift dann nicht, exakt der beobachtete Hänger
/// (1 nativer Thread spinnt auf 100%, alle anderen rayon-Worker idle,
/// Python-Hauptthread parkt in `WaitOnAddress` auf das `.collect()` der
/// gesamten Partie-Menge). Dieser Watchdog ist die einzige WIRKLICH
/// präemptive Absicherung: er schützt auch gegen künftige, heute noch
/// unbekannte unbegrenzte Schleifen tief im Aufrufbaum, ohne dass jede
/// einzelne Funktion selbst einen Deadline-Parameter durchreichen muss.
///
/// Trade-off: der gespawnte Thread wird NICHT abgebrochen (Rust/OS-Threads
/// sind nicht sicher von außen killbar) -- er läuft verwaist weiter, bis er
/// selbst terminiert oder der Prozess endet, und bindet bis dahin einen
/// CPU-Kern. Das ist bewusst hingenommen: besser 1 verwaister Kern als der
/// gesamte Chunk/Batch, der laut Beobachtung sonst komplett blockiert.
///
/// Review-Befund #23c (2026-10-01): bis dahin lieferte diese Funktion
/// `Option<T>`, und eine PANIC im Partie-Thread sah genauso aus wie eine
/// ueberschrittene Deadline -- der Thread endete, `tx` fiel ungesendet, und
/// `recv_timeout` kehrte (sofort!) mit `Disconnected` zurueck, was als
/// `None` und damit als "[Watchdog] ... Deadline" gemeldet wurde. Panicende
/// Partien fielen so still und falsch etikettiert aus den Korpora. Jetzt
/// faengt der Thread die Panic (`catch_unwind`) und reicht ihre Meldung als
/// [`WatchdogOutcome::Panicked`] zurueck; nur ein echtes Ueberschreiten ist
/// [`WatchdogOutcome::TimedOut`]. Der Standard-Panic-Hook druckt die Panic
/// weiterhin selbst nach stderr (mit Ort), `catch_unwind` aendert daran nichts.
pub(super) fn run_with_watchdog<F, T>(deadline: std::time::Duration, f: F) -> WatchdogOutcome<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    let (tx, rx) = std::sync::mpsc::channel::<Result<T, String>>();
    std::thread::spawn(move || {
        // `AssertUnwindSafe`: nach einer Panic wird KEIN Zustand der Closure
        // weiterverwendet -- die Partie wird verworfen, ihre thread-lokalen
        // Groessen sterben mit diesem frischen Thread.
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
            .map_err(|payload| panic_payload_message(&*payload));
        let _ = tx.send(result);
    });
    match rx.recv_timeout(deadline) {
        Ok(Ok(v)) => WatchdogOutcome::Done(v),
        Ok(Err(msg)) => WatchdogOutcome::Panicked(msg),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => WatchdogOutcome::TimedOut,
        // Der Thread endete, ohne zu senden, obwohl `catch_unwind` jede
        // abwickelnde Panic faengt -- bleibt nur ein Abbruch ohne Abwicklung
        // (z. B. eine Panic in einem Destruktor waehrend der Abwicklung). Als
        // Panic gemeldet, nicht als Deadline: es ging keine Zeit verloren.
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            WatchdogOutcome::Panicked("Partie-Thread endete ohne Ergebnis und ohne fangbare Panic".into())
        }
    }
}

/// Ergebnis von [`run_with_watchdog`]: fertig, Panic im Partie-Thread, oder
/// harte Deadline ueberschritten (Review #23c: die beiden letzten sind
/// verschiedene Fehler und werden getrennt gemeldet und gezaehlt).
pub(super) enum WatchdogOutcome<T> {
    Done(T),
    Panicked(String),
    TimedOut,
}

/// Zaehler der verworfenen Partien eines `run_net_self_play`-Aufrufs, getrennt
/// nach Ursache (Review #23c). Hauptpartien und Blatt-Ausspielen zusammen.
#[derive(Default)]
pub(super) struct SelfPlayAbortCounts {
    panics: AtomicU64,
    timeouts: AtomicU64,
}

impl SelfPlayAbortCounts {
    pub(super) fn note_panic(&self) {
        self.panics.fetch_add(1, Ordering::Relaxed);
    }
    pub(super) fn note_timeout(&self) {
        self.timeouts.fetch_add(1, Ordering::Relaxed);
    }
    /// Summenzeile fuer stderr, `None` wenn nichts abgebrochen ist.
    pub(super) fn summary_line(&self, prefix: &str) -> Option<String> {
        let p = self.panics.load(Ordering::Relaxed);
        let t = self.timeouts.load(Ordering::Relaxed);
        if p == 0 && t == 0 {
            return None;
        }
        Some(format!("[selfplay_aborts] prefix={prefix} panics={p} watchdog_timeouts={t}"))
    }
}

/// Lesbarer Text einer Panic-Nutzlast (`panic!("...")` liefert `&str` oder
/// `String`, alles andere ist selten und wird nur benannt).
fn panic_payload_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "<Panic-Nutzlast ohne Text>".to_string()
    }
}
