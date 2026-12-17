//! Abbruchgründe, Fortschrittsdatei und Heartbeat der Partie-Schleife (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Warum eine Partie-Schleife VOR `Phase::End` endete. `as_str` ist der Wert
/// des Summary-Feldes `abort_reason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GameAbort {
    /// [`MAX_GAME_STEPS`] (bzw. das Limit der Konfiguration) erreicht.
    StepLimit,
    /// Wanduhr-Haenger-Alarm hat gegriffen.
    HangAlarm,
}

impl GameAbort {
    fn as_str(self) -> &'static str {
        match self {
            GameAbort::StepLimit => "step_limit",
            GameAbort::HangAlarm => "hang_alarm",
        }
    }
}

/// Die eine Abbruchpruefung aller Partie-Schleifen (am Anfang jedes
/// Durchlaufs, NACH dem Hochzaehlen von `guard`). Schrittlimit zuerst: es ist
/// deterministisch und soll bei gleichzeitigem Erreichen gewinnen.
pub(super) fn game_loop_abort(
    guard: u32,
    max_steps: u32,
    t_start: std::time::Instant,
    hang_alarm_secs: u64,
) -> Option<GameAbort> {
    if guard > max_steps {
        Some(GameAbort::StepLimit)
    } else if t_start.elapsed().as_secs() >= hang_alarm_secs {
        Some(GameAbort::HangAlarm)
    } else {
        None
    }
}

/// Laute Zeile, wenn eine Partie abgebrochen wurde (beide Ursachen sind im
/// Normalbetrieb nie erreicht, siehe [`MAX_GAME_STEPS`]).
pub(super) fn report_game_abort(abort: GameAbort, game_seed: u64, steps: u32, t_start: std::time::Instant) {
    eprintln!(
        "⚠️  [game_abort] reason={} game_seed={game_seed} steps={steps} elapsed_s={:.1} -- \
         Partie UNVOLLSTAENDIG (completed=false), darf nicht gewertet werden.",
        abort.as_str(),
        t_start.elapsed().as_secs_f64()
    );
}

/// Schreibt die Vollstaendigkeits-Felder in ein Arena-Ergebnis: `completed`
/// IMMER (true nur bei `Phase::End`), `abort_reason` nur bei unvollstaendiger
/// Partie (`"step_limit"`, `"hang_alarm"`, oder `"loop_exit"`, wenn die
/// Schleife aus einem anderen Grund vor `Phase::End` endete).
pub(super) fn insert_completion_fields(result: &mut Value, completed: bool, abort: Option<GameAbort>) {
    if let Value::Object(map) = result {
        map.insert("completed".into(), json!(completed));
        if !completed {
            map.insert("abort_reason".into(), json!(abort_reason_str(abort)));
        }
    }
}

/// Wert von `abort_reason` einer unvollstaendigen Partie: der Grund aus
/// [`GameAbort`], sonst `"loop_exit"` (Schleife endete aus anderem Grund vor
/// `Phase::End`). Gemeinsam fuer Arena-Summary und Self-Play-Records.
pub(super) fn abort_reason_str(abort: Option<GameAbort>) -> &'static str {
    abort.map(GameAbort::as_str).unwrap_or("loop_exit")
}

// ── Fortschritts-Tracking: Einzelspiel-Flush + Heartbeat (Task #71) ─────────
// Wurzel-Problem (siehe self_play.py-Modulkommentar zum Chunk-Hänger-
// Supervisor): ein Chunk lief bisher komplett in EINEM Rust-Aufruf, der ALLE
// `n_games` Partien rayon-parallel spielt und erst am Ende (`.collect()`)
// irgendetwas zurückgibt -- ein harter Kill (Timeout) verwirft deshalb bis zu
// `chunk`-1 bereits fertige Partien, und der Supervisor kann "langsam unter
// Last" nicht von "tot" unterscheiden (beides sieht von außen gleich aus:
// keine Rückgabe). Fix, minimal-invasiv (Dateiformat der finalen .pkl bleibt
// UNVERÄNDERT): optional (beide Pfade `None` = Verhalten exakt wie vorher)
// schreibt JEDES fertige Spiel sofort eine Zeile in eine JSONL-Zwischendatei
// (`progress_path`), UND ein Hintergrund-Thread aktualisiert periodisch eine
// kleine Herzschlag-Datei (`heartbeat_path`) mit Zug-/Spielzählern -- der
// Python-Supervisor beobachtet deren mtime statt eines starren
// Chunk-Gesamttimeouts.

/// Öffnet (falls `progress_path` gesetzt) die JSONL-Zwischendatei im
/// Append-Modus. `None` (kein Pfad) hält das Verhalten identisch zu vorher
/// (kein Fortschritts-Tracking, z.B. Diagnose-/Arena-Aufrufe).
pub(super) fn open_progress_file(progress_path: Option<&str>) -> Option<Arc<Mutex<BufWriter<File>>>> {
    progress_path.map(|p| {
        let f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
            .unwrap_or_else(|e| panic!("Fortschritts-Datei '{p}' konnte nicht geoeffnet werden: {e}"));
        Arc::new(Mutex::new(BufWriter::new(f)))
    })
}

/// Schreibt EIN fertiges Spiel (dessen Step-Records) als eine JSONL-Zeile --
/// Thread-sicher (Mutex, mehrere rayon-Worker schreiben gleichzeitig
/// unterschiedliche Spiele fertig) und geflusht (minimiert das Zeitfenster
/// für eine unvollständige Zeile bei einem harten Kill mitten im Schreiben).
/// Best-effort: ein Schreibfehler (volle Platte etc.) darf den Self-Play-Lauf
/// selbst nicht abbrechen, nur diesen einen Fortschritts-Eintrag verlieren.
pub(super) fn append_game_progress(file: &Option<Arc<Mutex<BufWriter<File>>>>, steps: &[Value]) {
    if let Some(f) = file {
        if let Ok(line) = serde_json::to_string(steps) {
            if let Ok(mut guard) = f.lock() {
                let _ = writeln!(guard, "{line}");
                let _ = guard.flush();
            }
        }
    }
}

/// Startet (falls `heartbeat_path` gesetzt) einen Hintergrund-Thread, der
/// alle 2s den aktuellen Zug-/Spielzähler in eine kleine JSON-Datei schreibt
/// -- der Supervisor (self_play.py) killt einen Chunk nur noch, wenn deren
/// mtime für eine Weile stillsteht (unterscheidet "läuft noch, nur langsam
/// unter Last" von "hängt/ist tot"), statt bei jedem trägen, aber lebenden
/// Chunk vorschnell abzubrechen. `move_counter` wird aus den per-Zug-Schleifen
/// in `play_one_game`/`play_net_self_play_game` inkrementiert (feinere
/// Granularität als nur "Spiel fertig" -- ein einzelnes Spiel kann bei hohen
/// Sim-Zahlen selbst deutlich länger als die 120s-Herzschlag-Toleranz
/// brauchen). Rückgabe: Stop-Flag + Thread-Handle, MUSS nach dem parallelen
/// Batch über `stop_heartbeat_reporter` aufgeräumt werden.
pub(super) fn start_heartbeat_reporter(
    heartbeat_path: Option<String>,
    move_counter: Arc<AtomicU64>,
    games_counter: Arc<AtomicU64>,
) -> (Arc<AtomicBool>, Option<std::thread::JoinHandle<()>>) {
    let stop = Arc::new(AtomicBool::new(false));
    let handle = heartbeat_path.map(|hp| {
        let stop2 = Arc::clone(&stop);
        std::thread::spawn(move || {
            let write_once = |last: &mut (u64, u64)| {
                let cur = (move_counter.load(Ordering::Relaxed), games_counter.load(Ordering::Relaxed));
                if cur != *last {
                    let body = format!("{{\"moves_done\":{},\"games_done\":{}}}", cur.0, cur.1);
                    let _ = std::fs::write(&hp, body);
                    *last = cur;
                }
            };
            let mut last = (u64::MAX, u64::MAX); // erzwingt einen initialen Schreibvorgang
            loop {
                write_once(&mut last);
                if stop2.load(Ordering::Relaxed) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
            // Letzter Schreibvorgang nach dem Stop-Signal -- der finale Stand
            // (z.B. "alle Spiele fertig") muss sichtbar sein, auch wenn der
            // Supervisor genau in diesem Moment liest.
            write_once(&mut last);
        })
    });
    (stop, handle)
}

/// Signalisiert dem Heartbeat-Thread das Ende des Batches und wartet auf
/// dessen (kurzen) letzten Schreibvorgang -- verhindert einen verwaisten
/// Thread, wenn derselbe Prozess mehrere Self-Play-Aufrufe nacheinander macht.
pub(super) fn stop_heartbeat_reporter(stop: Arc<AtomicBool>, handle: Option<std::thread::JoinHandle<()>>) {
    stop.store(true, Ordering::Relaxed);
    if let Some(h) = handle {
        let _ = h.join();
    }
}

// ── agent_env-Action-Serializer ──────────────────────────────────────────────
