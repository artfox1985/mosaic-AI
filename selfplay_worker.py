"""Worker- und Supervisor-Baustein des Self-Play: Chunk-Prozess, Haenger-Schutz,
Fortschrittsrettung, Engine-Config-Probe.

Hier liegt, was `self_play.py` frueher zwischen Import und `generate_data`
trug: `_worker_run_chunk` (laeuft im Subprozess, setzt die Umgebung ueber
`selfplay_knobs.export_worker_env` und ruft einen der drei Rust-Einstiege),
`_run_chunk_supervised` (Herzschlag-Ueberwachung je Chunk), die
Zwischendatei-Helfer, die Keep-Awake-Hilfen und die Rezept-Waechter-Probe.
`self_play.py` importiert die Namen von hier (Re-Export), die Ablaufsteuerung
bleibt dort.

Neue Self-Play-Arme gehoeren in einen EIGENEN Baustein (CLAUDE.md,
"Ausfuehrungsdateien wachsen nicht mit jedem Arm"), nicht als Zweig hierher.
"""
import json
import multiprocessing as mp
import os
import queue as _queue_mod
import sys
import time

from selfplay_knobs import SelfPlayKnobs, export_worker_env

# ── Hänger-Schutz auf Prozessebene ───────────────────────────────────────────
# Fund (round_transition_deep.rs-Debugging, siehe dortige Kommentare zu
# Gamma-Pruning): die internen Rust-Timeouts (heuristic_game_timeout_secs /
# EXTRA_GAME_TIMEOUT_SECS) greifen unter realer Last nicht immer zuverlässig
# -- eine isolierte Wiederholung des exakten Seeds einer 40+ Minuten
# gehängten Partie lief sauber in 77s durch. Ursache: Gamma-Prunings
# Sample-Zahl hängt von Wall-Clock-Deadlines ab, wodurch derselbe Seed unter
# unterschiedlicher Systemlast unterschiedlich viel RNG verbraucht --
# "Seed -> deterministische Partie" gilt nicht mehr uneingeschränkt. Da das
# nicht auf eine einzelne behebbare Zeile zurückgeführt werden konnte, hier
# stattdessen ein externes Sicherheitsnetz: jeder Chunk läuft in einem
# eigenen Subprozess mit Wall-Clock-Timeout; hängt er, wird er hart beendet
# und (mit neuem Seed, da chunk_idx den Seed mitbestimmt) automatisch neu
# versucht, statt den ganzen Lauf zu blockieren.
GAME_HANG_SAFETY_FACTOR = 5  # externe Grenze = Vielfaches des internen Timeouts
MIN_CHUNK_TIMEOUT_SECS = 120
# Aeusserer Not-Deckel, NICHT der primaere Kill-Trigger (seit Task #71 ist das
# der Herzschlag, HEARTBEAT_TIMEOUT_SECS unten): faengt nur den Fall, dass der
# Herzschlag dauerhaft weiterlaeuft, ohne dass der Chunk je fertig wird. Die
# Haenger sind INTRINSISCH (seltener Spielzustand -> 1 Rust-Thread spinnt auf
# 100%, alle anderen rayon-Worker idle; py-spy-Dump: Python-Hauptthread parkt
# in rayons WaitOnAddress). Bis 2026-12-21 klemmte eine feste Obergrenze von
# 450 s (2026-07-21, Heuristik-Zeit) die Formel in `_chunk_timeout_secs`: sie
# kannte weder Chunk-Groesse noch Netzkosten noch Maschine und beendete Chunks,
# die nachweislich Fortschritt machten (g4-Erzeugung Seed 1, Chunk-Seed
# 20400032; Zweitmaschine 537 s je Policy-Chunk). Damit entschied die Wanduhr,
# welche (bevorzugt lange) Partien ins Korpus kommen. Seitdem gilt die Formel
# ungeklemmt (PREREG_entity_g4_experiment_plan.md par.7 Nr. 13).
# Task #71: primärer Kill-Trigger -- der Supervisor beendet einen Chunk NICHT
# mehr, sobald er insgesamt "zu lange" braucht (das verwechselt "langsam
# unter Last" mit "tot"), sondern nur noch, wenn der Fortschritts-Herzschlag
# (Rust schreibt ihn per Zug, siehe self_play.rs::start_heartbeat_reporter)
# für HEARTBEAT_TIMEOUT_SECS ausbleibt. WICHTIG: der Zug-Zähler tickt NICHT
# während eines laufenden Rundenübergangs-Samplings (das passiert innerhalb
# EINES Zugs, bevor der nächste Zähler-Tick kommt) -- der theoretische
# Worst-Case-Abstand zweier Ticks (falls ALLE Not-Deckel gleichzeitig voll
# ausgeschöpft würden, was die Kalibrierung nie beobachtet hat) liegt bei
# Runde 2/3 bei bis zu ~130s (75s Rundenübergang + 55s Bootstrap-Fortsetzung,
# siehe round_transition_deep.rs-Konstanten). 180s Toleranz lässt dafür
# komfortabel Luft, bleibt aber weit unter dem alten starren 450s-Deckel.
HEARTBEAT_TIMEOUT_SECS = 180
HEARTBEAT_POLL_INTERVAL_SECS = 5
MAX_CONSECUTIVE_CHUNK_FAILURES = 3


# ── Windows Keep-Awake (verhindert System-Standby während eines Laufs) ──────
# Fund (2026-07-22): der Nacht-Batch (--mode network, 2000 Spiele) brach nach
# 300/2000 Spielen mitten im Fortschritt ab -- Log endet fehlerlos (kein
# Chunk-Hänger, kein Traceback), Harness meldet den Prozess um ~00:30 Uhr als
# "killed". Ursache: Windows-Standby, nicht der Chunk-Supervisor. Diese
# Prozess-lokale API haelt das System wach, SOLANGE dieser Python-Prozess
# lebt (ES_SYSTEM_REQUIRED) -- bewusst OHNE ES_DISPLAY_REQUIRED, der Monitor
# darf ausgehen. Kein Eingriff in Systemeinstellungen/Registry, wirkt nur für
# diesen Prozess und wird beim Lauf-Ende (auch bei Fehlern, via `finally`)
# wieder auf ES_CONTINUOUS zurückgesetzt.
_ES_CONTINUOUS = 0x80000000
_ES_SYSTEM_REQUIRED = 0x00000001


def _keep_system_awake() -> None:
    if sys.platform != "win32":
        return
    try:
        import ctypes
        ctypes.windll.kernel32.SetThreadExecutionState(_ES_CONTINUOUS | _ES_SYSTEM_REQUIRED)
    except Exception:
        pass  # Best-effort -- ein fehlender Keep-Awake darf den Lauf nicht verhindern.


def _allow_system_sleep() -> None:
    if sys.platform != "win32":
        return
    try:
        import ctypes
        ctypes.windll.kernel32.SetThreadExecutionState(_ES_CONTINUOUS)
    except Exception:
        pass


def _internal_game_timeout_secs(sims: int, has_model: bool) -> int:
    """Spiegelt self_play.rs::heuristic_game_timeout_secs/EXTRA_GAME_TIMEOUT_SECS,
    um die externe Supervisor-Grenze proportional dazu zu skalieren.
    Task #71: EXTRA_GAME_TIMEOUT_SECS neu kalibriert (12+75+75+45=207 statt
    5+30+30+30=95, siehe round_transition_deep.rs -- die alten Zeitbudgets
    waren als primärer Cutoff zu knapp bemessen, jetzt nur noch Not-Deckel)."""
    base = max(30, (sims * 3) // 10)
    if has_model:
        base += 12 + 75 + 75 + 45  # EXTRA_GAME_TIMEOUT_SECS (Runde 4..1)
    return base


def _chunk_timeout_secs(n_games: int, threads: int, sims: int, has_model: bool) -> int:
    workers = threads if threads and threads > 0 else (os.cpu_count() or 1)
    waves = -(-n_games // max(1, workers))  # ceil
    per_game = _internal_game_timeout_secs(sims, has_model)
    return max(MIN_CHUNK_TIMEOUT_SECS, waves * per_game * GAME_HANG_SAFETY_FACTOR)


def _scale_timeout_for_followups(timeout_secs: int, leaf_sample_k: int, excursion_prob: float) -> int:
    """Not-Deckel fuer Folgepartien im SELBEN Worker-Faden: Blatt-Stichprobe (par.7f, k Rest-Partien je
    Hauptpartie) und Ausflug (`MOSAIC_EXCURSION_PROB`, mit dieser Wahrscheinlichkeit ein Ausflug je
    Hauptpartie). Beide verlaengern den Chunk, der Herzschlag bleibt der primaere Kill-Trigger. Ohne die
    Ausflug-Anhebung riss der Einpass-Ausflugs-Chunk (50 + 50) den Deckel (466 s gegen 450 s,
    PREREG_entity_g4_experiment_plan.md par.11d Nr. 9). Ohne beide Knoepfe unveraendert."""
    if leaf_sample_k:
        timeout_secs *= 1 + leaf_sample_k
    if excursion_prob:
        timeout_secs = int(round(timeout_secs * (1 + excursion_prob)))
    return timeout_secs


def _worker_run_chunk(mode, model, n, simulations, c_puct, seed, threads, prefix,
                      add_root_noise, deterministic, record_rtv, queue, progress_path,
                      heartbeat_path, knobs: SelfPlayKnobs, seed_positions_offset=0,
                      engine_config_only=False):
    """Läuft im Subprozess (siehe Modul-Kommentar oben) -- reine Rust-Aufruf-
    Weiterleitung, damit sie per multiprocessing.Process spawnbar ist.
    `progress_path`/`heartbeat_path` (Task #71): an die Rust-Seite
    durchgereicht -- Einzelspiel-Flush (JSONL) + periodischer Herzschlag,
    siehe self_play.rs::run_net_self_play & Geschwister. `record_rtv`
    (Task #85): steuert das teure round_transition_value-Sampling, siehe
    --rtv-Flag-Hilfetext. Bei mode == "mcts" ohne Modell irrelevant (rtv
    wurde dort noch nie berechnet).
    `knobs` (`SelfPlayKnobs`): die Knopf-Parameter; ihre Umgebungsvariablen
    setzt `export_worker_env` hier VOR dem `import mosaic_rust` in DIESEM
    Subprozess (jeder Chunk laeuft in einem frischen `mp.Process`, der
    OnceLock-Cache der Rust-Seite wird also pro Chunk neu initialisiert --
    kein Stale-Value-Risiko ueber Chunks hinweg). Die Bedeutung je Knopf steht
    in der Klasse.
    `engine_config_only` (Rezept-Waechter, `check_engine_config`): nach dem
    Setzen der Umgebung und dem Import NUR `engine_config_json()` melden und
    ohne Partie enden -- so sieht der Waechter genau die Konfiguration, die ein
    Chunk-Prozess liest, nicht die des Elternprozesses (dem fehlen die hier
    gesetzten Variablen)."""
    export_worker_env(knobs)
    try:
        import mosaic_rust as mr
        if engine_config_only:
            queue.put(("engine_config", mr.engine_config_json()))
            return
        if mode == "network":
            raw = mr.net_self_play_games(
                model_path=model, n_games=n, base_sims=simulations, c_puct=c_puct,
                seed=seed, num_threads=threads, prefix=prefix,
                add_root_noise=add_root_noise, deterministic=deterministic,
                record_rtv=record_rtv,
                pcr_full_prob=knobs.pcr_full_prob, pcr_cheap_sims=knobs.pcr_cheap_sims,
                progress_path=progress_path, heartbeat_path=heartbeat_path,
                seed_positions_path=knobs.seed_positions, seed_positions_offset=seed_positions_offset,
                spec=knobs.spec,
            )
        elif mode == "mcts" and model:
            raw = mr.self_play_games_with_net_labels(
                model_path=model, n_games=n, base_sims=simulations,
                seed=seed, num_threads=threads, prefix=prefix,
                record_rtv=record_rtv,
                progress_path=progress_path, heartbeat_path=heartbeat_path,
                heuristik_variante=knobs.heuristik_variante,
            )
        else:
            # Die Variante gehoert AUCH auf diesen Pfad (2026-09-12):
            # ohne sie haette `--heuristik-variante` ohne `--model` still
            # ein hv1-Korpus erzeugt -- genau die Bauform, an der am 2026-08-26
            # ein falscher Befund entstand. Ein Wheel, das den Parameter noch
            # nicht kennt (jedes eingefrorene Artefakt vor diesem Tag), wirft
            # hier TypeError; deshalb nur mitgeben, wenn nicht der Default
            # gefahren wird -- der Golden-Probe-Lauf eines alten Artefakts
            # bleibt damit Zeichen fuer Zeichen derselbe Aufruf.
            extra = ({} if knobs.heuristik_variante == "hv1"
                     else {"heuristik_variante": knobs.heuristik_variante})  # konvention-ok: Feldname der pyo3-Signatur
            raw = mr.self_play_games(
                n_games=n, base_sims=simulations, seed=seed,
                num_threads=threads, prefix=prefix,
                progress_path=progress_path, heartbeat_path=heartbeat_path,
                **extra,
            )
        queue.put(("ok", raw))
    except Exception as e:  # pragma: no cover
        queue.put(("error", repr(e)))
    except BaseException as e:  # pragma: no cover
        # Code-Review 2026-09-26 #23: eine Rust-Panic AUSSERHALB der
        # Partie-Kapsel (Setup, Netz laden) kommt als pyo3 `PanicException`
        # an, und die erbt von BaseException, nicht von Exception -- sie lief
        # an der Zeile darueber vorbei, der Prozess starb stumm, und der
        # Supervisor meldete sie 180 s spaeter als "Herzschlag ausgeblieben".
        # Jetzt wird sie als das gemeldet, was sie ist. KeyboardInterrupt/
        # SystemExit bleiben unberuehrt. Panics INNERHALB einer Partie faengt
        # der Rust-Watchdog (self_play.rs run_with_watchdog); die sieht Python
        # nicht.
        if type(e).__name__ != "PanicException":
            raise
        queue.put(("panic", repr(e)))


def _recover_partial_progress(progress_path) -> list[list[dict]]:
    """Liest eine (möglicherweise durch einen harten Kill mitten im Schreiben
    abgebrochene) JSONL-Fortschrittsdatei -- eine Zeile je fertigem Spiel
    (siehe self_play.rs::append_game_progress). Toleriert eine unvollständige
    LETZTE Zeile (Kill mitten im Schreibvorgang, trotz Flush ein theoretisch
    möglicher Rest-Fall bei OS-Puffergrenzen) -- überspringt sie stumm statt
    abzustürzen. Gibt eine Liste bereits vollständiger Spiele zurück (je eine
    Step-Liste, direkt kompatibel mit `_group_by_game`s Rückgabeformat)."""
    games: list[list[dict]] = []
    if progress_path is None or not progress_path.exists():
        return games
    with open(progress_path, "r", encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            try:
                game_steps = json.loads(line)
            except json.JSONDecodeError:
                continue  # unvollständige/kaputte letzte Zeile -- verwerfen, nicht crashen
            if isinstance(game_steps, list) and game_steps:
                games.append(game_steps)
    return games


def _cleanup_progress_files(progress_path, heartbeat_path) -> None:
    """Räumt die Zwischendateien eines Chunk-Versuchs auf (best-effort) --
    weder auf Erfolg (Inhalt bereits im `raw`-JSON enthalten) noch auf
    Wiederherstellung (Inhalt bereits ins `buffer` übernommen) wird die
    JSONL/Heartbeat-Datei noch gebraucht."""
    for p in (progress_path, heartbeat_path):
        if p is not None:
            try:
                p.unlink(missing_ok=True)
            except OSError:
                pass


def _run_chunk_supervised(mode, model, n, simulations, c_puct, seed, threads, prefix,
                          add_root_noise, deterministic, record_rtv, timeout_secs,
                          progress_path, heartbeat_path, knobs: SelfPlayKnobs,
                          seed_positions_offset=0) -> str | None:
    """Führt einen Chunk in einem Subprozess aus. Task #71: der primäre
    Kill-Trigger ist jetzt der Fortschritts-HERZSCHLAG (`heartbeat_path`s
    mtime), nicht mehr ein starres Gesamt-Timeout -- unterscheidet "läuft
    noch, nur langsam unter Last" von "hängt/ist tot". `timeout_secs` bleibt
    als äußerer Not-Deckel (`_chunk_timeout_secs`) zusätzlich aktiv.
    Gibt das rohe JSON zurück, oder None bei Hänger/Timeout (Aufrufer liest
    dann `progress_path` für die bereits geflushten Spiele und retried nur
    den fehlenden Rest -- siehe `generate_data`)."""
    queue: mp.Queue = mp.Queue()
    proc = mp.Process(
        target=_worker_run_chunk,
        args=(mode, model, n, simulations, c_puct, seed, threads, prefix,
              add_root_noise, deterministic, record_rtv, queue,
              str(progress_path), str(heartbeat_path), knobs, seed_positions_offset),
    )
    proc.start()
    t_start = time.time()
    last_heartbeat_seen = t_start  # Prozessstart zaehlt als initialer Herzschlag

    def _result(status, payload):
        """Ergebnis aus der Queue auswerten -- EIN Pfad fuer den regulaeren
        Poll und fuer die Nachlese nach einem Prozessende."""
        proc.join()
        if status == "error":
            raise RuntimeError(f"Rust-Self-Play-Fehler im Subprozess: {payload}")
        if status == "panic":
            # Code-Review #23: ehrlich als Panic melden, dann derselbe Weg wie
            # bisher (Rettung der geflushten Partien, neuer Seed) -- nur ohne
            # die 180 s Wartezeit bis zum Herzschlag-Timeout.
            print(f"  ⚠️  Rust-PANIC im Subprozess (Seed {seed}) ausserhalb der Partie-Kapsel: "
                  f"{payload} -- kein Haenger. Versuche mit neuem Seed erneut.")
            return None
        return payload

    while True:
        # WICHTIG: das Ergebnis MUSS aus der Queue gelesen werden, während wir
        # warten, nicht erst nach proc.join() -- der Payload (JSON mehrerer
        # Partien) kann den OS-Pipe-Puffer überschreiten; der Feeder-Thread des
        # Kindprozesses blockiert dann beim Schreiben, und der Prozess bleibt
        # "am Leben", bis jemand aus der Queue liest. Ein join() VOR dem get()
        # würde also bei jedem größeren Chunk fälschlich als Hänger erkannt
        # (klassische multiprocessing-Falle, siehe Queue-Doku). Kurzes Poll-
        # Intervall statt eines einzigen langen `get(timeout=...)`, damit wir
        # zwischendurch den Herzschlag prüfen können.
        try:
            status, payload = queue.get(timeout=HEARTBEAT_POLL_INTERVAL_SECS)
        except _queue_mod.Empty:
            pass
        else:
            return _result(status, payload)

        # Code-Review #23: Prozess tot, aber nichts in der Queue -- kein Haenger,
        # sondern ein Absturz, den Python nicht als Ausnahme sieht (z.B. Rust
        # `abort`, Zugriffsfehler). Bisher lief dieser Fall ins
        # Herzschlag-Timeout und hiess dann "Herzschlag ausgeblieben". Vor dem
        # Urteil EINE Nachlese: das Kind kann sein Ergebnis zwischen dem Poll
        # oben und dieser Pruefung noch geschrieben haben.
        if not proc.is_alive():
            try:
                status, payload = queue.get(timeout=HEARTBEAT_POLL_INTERVAL_SECS)
            except _queue_mod.Empty:
                proc.join()
                print(f"  ⚠️  Subprozess (Seed {seed}) beendet OHNE Ergebnis, Exit-Code "
                      f"{proc.exitcode} -- Absturz, kein Haenger. Versuche mit neuem Seed erneut.")
                return None
            return _result(status, payload)

        try:
            hb_mtime = heartbeat_path.stat().st_mtime
            if hb_mtime > last_heartbeat_seen:
                last_heartbeat_seen = hb_mtime
        except FileNotFoundError:
            pass  # Noch kein Herzschlag geschrieben -- Prozessstart bleibt Referenz.

        stale_secs = time.time() - last_heartbeat_seen
        elapsed_secs = time.time() - t_start
        if stale_secs > HEARTBEAT_TIMEOUT_SECS:
            print(f"  ⚠️  Herzschlag ausgeblieben (Seed {seed}, {stale_secs:.0f}s ohne Fortschritt) -- "
                  f"beende Subprozess und versuche mit neuem Seed erneut.")
        elif elapsed_secs > timeout_secs:
            print(f"  ⚠️  Chunk-Notdeckel erreicht (Seed {seed}, > {timeout_secs}s trotz Herzschlag) -- "
                  f"beende Subprozess und versuche mit neuem Seed erneut.")
        else:
            continue
        proc.terminate()
        proc.join(10)
        if proc.is_alive():  # pragma: no cover
            proc.kill()
            proc.join()
        return None


ENGINE_CONFIG_PROBE_TIMEOUT_SECS = 300



def _probe_worker_engine_config(mode, model, knobs: SelfPlayKnobs) -> dict:
    """Rezept-Waechter: `engine_config_json()` so, wie ein CHUNK-Prozess sie
    sieht. Startet `_worker_run_chunk` mit demselben Knopf-Satz wie ein
    echter Chunk (`knobs`), aber mit `engine_config_only=True`: Umgebung
    setzen, `mosaic_rust` importieren, Konfiguration melden, ohne Partie
    enden.

    Warum ein eigener Prozess statt `mosaic_rust.engine_config_json()` hier:
    der Elternprozess kennt die Variablen nicht, die erst der Worker setzt
    (`MOSAIC_RETURN_ORDER_RANDOM_P` u.a.), und haette seine OnceLocks unter
    Umstaenden schon gelesen. Gemessen werden soll, was spielt."""

    queue: mp.Queue = mp.Queue()
    proc = mp.Process(
        target=_worker_run_chunk,
        args=(mode, model, 0, 0, 0.0, 0, 0, "engine_config_probe", False, False, False,
              queue, None, None, knobs),
        kwargs={"engine_config_only": True},
    )
    proc.start()
    try:
        status, payload = queue.get(timeout=ENGINE_CONFIG_PROBE_TIMEOUT_SECS)
    except _queue_mod.Empty:
        proc.terminate()
        proc.join(10)
        raise SystemExit(f"❌ Rezept-Waechter: der Probe-Prozess meldete binnen "
                         f"{ENGINE_CONFIG_PROBE_TIMEOUT_SECS}s keine engine_config -- Abbruch.")
    proc.join()
    if status != "engine_config":
        raise SystemExit(f"❌ Rezept-Waechter: Probe-Prozess meldete {status!r}: {payload}")
    return json.loads(payload)

