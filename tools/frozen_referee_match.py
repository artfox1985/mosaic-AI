"""Wave-3-Referee (PREREG_agent_encapsulation.md par.8): Partie-Serie Seite A
(aktuelle Engine, in-process, mit Spec-Parameter) gegen Seite B (gefrorenes
Artefakt, eigener Worker-Prozess). Der Referee ist Regel-Autoritaet: er haelt
den Zustand ueber `mosaic_rust.RefereeGame` (der AKTUELLEN Engine), validiert
jede Worker-Aktion HART gegen die aktuell legalen Zuege -- eine illegale
Aktion ist ein Abbruch mit Diagnose, keine stille Korrektur.

VOR jeder Serie:
  (a) statischer Handshake: Manifest-`contract_hash` gegen das aktuelle
      `mosaic_rust.engine_config_json()`s `contract_hash`. Mismatch =
      Verweigerung; Override nur per `--force-cross-era` (mit Warntext).
  (b) Golden-Selbsttest: `golden_probe.json` wird gegen den frisch
      gestarteten Worker nachgespielt (exakter Aktions-Vergleich).
      Abweichung = Verweigerung.

Aufruf-Beispiel (Kernbeweis, Artefakt gegen Artefakt auf denselben Spec/Sims
wie `net_vs_net_arena_match`):
    python tools/frozen_referee_match.py \\
        --artifact-dir models/frozen_champions/v21_2d_brierbest \\
        --model-a models/frozen_champions/v21_2d_brierbest/model.onnx \\
        --spec-a models/frozen_champions/v21_2d_brierbest/spec.json \\
        --sims-a 400 --sims-worker 400 --n-games 8 --seeds 900001,900002,...

ZWEI ZUSAETZE FUER DIE STARTKUPPEL-GEGENPROBE (`PREREG_start_dome_choice.md`
par.4/par.8, Nutzer-Entscheid 2026-09-12 "Weg 3")
-------------------------------------------------------------------------
`--heuristic-a`: Seite A spielt NETZLOS die lebende `hv1`-Heuristik. Der
bestehende In-Process-Pfad `RefereeGame::drafting_decide_and_apply_inprocess`
verlangt einen Modellpfad als `String` (referee.rs:689-691) und taugt dafuer
nicht; genommen wird stattdessen `mosaic_rust.heuristic_arena_choice_state_json`
(lib.rs:1300-1313) -- dieselbe Auswahl, die auch `HeuristicArenaAgent::decide`
benutzt (referee.rs:149-169) -- und der Zug geht ueber
`drafting_apply_external` zurueck, also durch dieselbe harte Legalitaets-
pruefung wie ein Worker-Zug. Tiling und Startsetzung der Seite A loest der
Referee weiter selbst auf (`resolve_tiling_step` / `choose_start_placement`,
referee.rs:508/531) -- beides ist auf `hv1` verdrahtet und damit genau das,
was diese Seite sein soll.

`--force-start-slot-artifact N`: erzwingt den Startkuppel-SLOT der
Artefakt-Seite (N = row*3+col, 0..8). Der Worker des Artefakts kann das NICHT
(sein Wheel kennt `MOSAIC_START_SLOT_P0/P1` nicht), deshalb rechnet fuer
diese EINE Anfrage das LEBENDE Wheel:
`mosaic_rust.start_placement_choice_state_json` mit gesetztem Knopf, danach
wird die Variable sofort wieder entfernt -- sie darf beim Aufloesen der
Seite A in `advance_to_decision` nicht stehen, sonst bekaeme hv1 denselben
Zwang (referee.rs:508 ruft `choose_start_placement`, und das liest den Knopf
je Aufruf, self_play.rs:1242-1272).

BENANNTER KONFUND, nicht verschweigen: `choose_start_placement_json` des
LEBENDEN Wheels ignoriert `search_config` und `game_seed`
(`let _ = (search_config, game_seed);`, referee.rs:121) und ruft die
hv1-Handregel. Unter `--force-start-slot-artifact` setzt die Artefakt-Seite
ihre Startkuppel also nach hv1-Handregel im erzwungenen Slot, nicht nach
ihrer eigenen Variante. Gemessen wird damit "hv2 spielt eine Partie, die in
Slot N beginnt", nicht "hv2 waehlt Slot N".
"""
from __future__ import annotations

import argparse
import json
import multiprocessing as mp
import os
import subprocess
import sys
import time
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent

# Lazy und gecacht: `analyze_game_log` ist der Ort, an dem die Log-Regexe 1:1
# aus den `log_event`-Formatstrings der Engine stehen. Hier wird EINE davon
# gebraucht (START_TILE), und nur wenn die Slot-Kontrolle laeuft -- nachbauen
# waere eine zweite Wahrheit ueber dasselbe Format.
_LOG_PATTERNS: tuple | None = None


def _start_tile_pattern() -> tuple:
    global _LOG_PATTERNS
    if _LOG_PATTERNS is None:
        tools_dir = str(REPO / "tools")
        if tools_dir not in sys.path:
            sys.path.insert(0, tools_dir)
        from analyze_game_log import PATTERNS, ROUND_PREFIX

        _LOG_PATTERNS = (PATTERNS["START_TILE"], ROUND_PREFIX)
    return _LOG_PATTERNS


def realised_start_slot(log: list[str], name: str) -> int | None:
    """Slot-Index (row*3+col) der Startkuppel von Spieler `name` aus der
    START_TILE-Logzeile; None, wenn keine gefunden.

    KONTROLLE fuer `--force-start-slot-artifact`: ein belegter Slot faellt in
    der Engine auf die Bestandswahl zurueck (self_play.rs:1300-1302), die
    Erzwingung ist also eine Bitte und kein Zwang. Ohne diese Zahl waere eine
    Messung des Bestands unter dem Etikett "Slot N" moeglich.
    """
    start_tile, round_prefix = _start_tile_pattern()
    for raw_line in log or []:
        if raw_line.startswith("#"):
            continue
        m = round_prefix.match(raw_line)
        text = m.group(2) if m else raw_line
        mm = start_tile.match(text)
        if mm and mm.group("name") == name:
            return int(mm.group("row")) * 3 + int(mm.group("col"))
    return None


def forced_start_placement_live(mr, rg, pi: int, slot: int) -> dict:
    """Startsetzung der Artefakt-Seite auf dem LEBENDEN Wheel, mit erzwungenem
    Slot -- der einzige Weg, den Knopf auf eine Seite anzuwenden, deren
    eigenes Wheel ihn nicht kennt.

    Der Knopf wird NUR fuer diesen einen Aufruf gesetzt und danach entfernt:
    `advance_to_decision` loest die Startsetzung der nicht-externen Seite
    selbst ueber `choose_start_placement` auf (referee.rs:508), und die liest
    dieselbe Variable. Stuende sie noch, bekaeme die Gegenseite denselben
    Zwang und die Messung waere keine Ein-Seiten-Messung mehr.

    Die Prozessumgebung ist je PROZESS eigen: mit `--workers > 1` laeuft jeder
    Seed-Block in einem eigenen Kindprozess (`_play_block` ueber `mp.Pool`),
    und innerhalb eines Blocks laufen die Partien nacheinander. Es gibt also
    keine zweite Partie, die waehrend dieser paar Mikrosekunden dieselbe
    Variable liest.
    """
    knob = f"MOSAIC_START_SLOT_P{pi}"
    os.environ[knob] = str(slot)
    try:
        raw = mr.start_placement_choice_state_json(rg.state_json(), pi, rg.game_seed(), None)
    finally:
        os.environ.pop(knob, None)
    return json.loads(raw)


def load_manifest(artifact_dir: Path) -> dict:
    return json.loads((artifact_dir / "manifest.json").read_text(encoding="utf-8"))


def static_handshake(manifest: dict, force_cross_era: bool) -> dict:
    import mosaic_rust as mr

    current = json.loads(mr.engine_config_json())
    artifact_hash = manifest["contract_hash"]
    current_hash = current["contract_hash"]
    ok = artifact_hash == current_hash
    result = {"ok": ok, "artifact_contract_hash": artifact_hash, "current_contract_hash": current_hash}
    if not ok and not force_cross_era:
        # f-String statt `.format()`: die alte Fassung hatte ein `{art}` im
        # Text, uebergab aber `kind=` -- der Abbruch endete in einem
        # `KeyError: 'art'` statt in dieser Meldung. Aufgefallen am
        # 2026-08-27, bevor die erste echte Kontraktaenderung ihn ausloeste;
        # dieser Zweig lief bis dahin nie, weil der Handshake immer gruen war.
        raise SystemExit(
            f"HANDSHAKE ROT: Artefakt-contract_hash={artifact_hash} != aktuelle "
            f"Engine {current_hash}. Verweigert (par.8: Kanten ueber die "
            "Fix-Grenze nie mischen). Override nur per --force-cross-era "
            "(Cross-Aera-Messung, Ergebnis mit Vorsicht lesen -- Regel-/"
            "Kontrakt-Drift zwischen den Seiten ist dann moeglich)."
        )
    if not ok:
        print(
            f"[referee] WARNUNG: --force-cross-era aktiv, Handshake ROT "
            f"(artifact={artifact_hash} != current={current_hash}) -- Ergebnis ist eine "
            f"Cross-Aera-Messung, keine reine Champion-Bewertung.",
            file=sys.stderr,
        )
    return result


class WorkerProc:
    """Haelt den persistenten Worker-Subprozess, JSON-Zeilen-Protokoll."""

    def __init__(self, python_exe: Path, worker_script: Path, artifact_dir: Path, sims: int, c_puct: float):
        self.proc = subprocess.Popen(
            [str(python_exe), str(worker_script), str(artifact_dir), "--sims", str(sims), "--c-puct", str(c_puct)],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            encoding="utf-8",
            bufsize=1,
        )
        self.n_calls = 0
        self.total_wait_s = 0.0

    def ask(self, state_json: str, seed: int, sims: int | None = None, c_puct: float | None = None):
        # PER-ENTSCHEIDUNG-Protokoll (par.8d): EINE Anfrage = EINE
        # Drafting-Entscheidung -- kein `rot_seed` mehr, siehe
        # frozen_champion_worker.py-Doku.
        req = {"state": state_json, "seed": seed}
        if sims is not None:
            req["sims"] = sims
        if c_puct is not None:
            req["c_puct"] = c_puct
        t0 = time.perf_counter()
        assert self.proc.stdin is not None and self.proc.stdout is not None
        self.proc.stdin.write(json.dumps(req) + "\n")
        self.proc.stdin.flush()
        line = self.proc.stdout.readline()
        self.total_wait_s += time.perf_counter() - t0
        self.n_calls += 1
        if not line:
            err = self.proc.stderr.read() if self.proc.stderr else ""
            raise RuntimeError(f"Worker hat die Verbindung beendet (kein Response). stderr:\n{err}")
        resp = json.loads(line)
        if not resp.get("ok"):
            raise RuntimeError(f"Worker meldet Fehler: {resp.get('error')}")
        return resp["action"], resp.get("value")

    def _roundtrip(self, req: dict) -> dict:
        """Eine Anfrage, eine Antwort -- gemeinsamer Rumpf fuer alle Arten."""
        t0 = time.perf_counter()
        assert self.proc.stdin is not None and self.proc.stdout is not None
        self.proc.stdin.write(json.dumps(req) + "\n")
        self.proc.stdin.flush()
        line = self.proc.stdout.readline()
        self.total_wait_s += time.perf_counter() - t0
        self.n_calls += 1
        if not line:
            err = self.proc.stderr.read() if self.proc.stderr else ""
            raise RuntimeError(f"Worker hat die Verbindung beendet (kein Response). stderr:\n{err}")
        resp = json.loads(line)
        if not resp.get("ok"):
            raise RuntimeError(f"Worker meldet Fehler: {resp.get('error')}")
        return resp

    def ask_tiling(self, state_json: str) -> dict:
        """Platzierungs-Schritt der gefrorenen Seite.

        Seit 2026-08-26: bis dahin loeste der Referee das Tiling selbst auf,
        ueber einen auf `hv1` verdrahteten Pfad. Ein `hv2`-Artefakt haette
        damit als `hv1` gekachelt.
        """
        return self._roundtrip({"kind": "tiling", "state": state_json})["step"]

    def ask_start_placement(self, state_json: str, pi: int, game_seed: int) -> dict:
        """Startsetzung der gefrorenen Seite.

        `pi` kommt aus `pending_start_placement_player()`, nicht aus
        `current_player()` -- in dieser Phase kann der Nicht-Starter zuerst
        dran sein. `game_seed`, weil `hv2` unter mehreren Kandidaten
        seed-basiert waehlen.
        """
        return self._roundtrip({"kind": "start_placement", "state": state_json,
                                "pi": pi, "game_seed": game_seed})["placement"]

    def close(self):
        try:
            if self.proc.stdin:
                self.proc.stdin.close()
        except Exception:
            pass
        try:
            self.proc.wait(timeout=5)
        except Exception:
            self.proc.terminate()


def golden_selftest_heuristic(worker_python, artifact_dir, repo) -> None:
    """Golden-Selbsttest eines HEURISTIK-Artefakts: Self-Play-Reproduktion.

    Die Welle-3-Sonde prueft Drafting-Zustaende und deckt fuer eine Heuristik
    damit nur die halbe Identitaet ab (par.9). Hier laeuft stattdessen das
    dafuer gebaute Werkzeug -- mit dem Interpreter des Artefakts, also als
    KONSERVIERUNGS-Pruefung und nicht als Drift-Test.

    Wirft `SystemExit` bei Abweichung. Es gibt bewusst keine Rueckgabe von
    "Abweichungen zum Weiterreichen": ein Artefakt, das seine eigene Probe
    nicht mehr trifft, darf nicht in eine Messung.
    """
    print(f"[referee] Golden-Selbsttest ({artifact_dir.name}): Self-Play-Reproduktion ...",
          file=sys.stderr, flush=True)
    r = subprocess.run(
        [str(worker_python), "-X", "utf8", "-u",
         str(repo / "tools" / "verify_frozen_heuristic.py"),
         "--artifact-dir", str(artifact_dir), "--venv"],
        cwd=str(repo), text=True, encoding="utf-8", capture_output=True)
    if r.returncode != 0:
        raise SystemExit(
            f"GOLDEN-SELBSTTEST ROT ({artifact_dir.name}, Self-Play-Reproduktion). Verweigert."
            + chr(10) + (r.stdout or "")[-1500:] + (r.stderr or "")[-1500:])
    print(f"[referee] Golden-Selbsttest gruen ({artifact_dir.name}).", file=sys.stderr)


def golden_selftest(worker: WorkerProc, golden_probe: dict) -> list[dict]:
    """Spielt golden_probe.json gegen den Worker nach, exakter Vergleich.
    Gibt die Liste der Abweichungen zurueck (leer = gruen)."""
    mismatches = []
    for p in golden_probe["probes"]:
        state_json = json.dumps(p["state"])
        action, value = worker.ask(state_json, p["seed"], sims=p["sims"], c_puct=p["c_puct"])
        if action != p["expected_action"]:
            mismatches.append(
                {"probe_id": p["probe_id"], "round": p["round"], "expected": p["expected_action"], "got": action}
            )
    return mismatches


_PROGRESS_QUEUE = None  # Kindprozesse: Partie-Ergebnisse an den Elternprozess (Blockzeile statt Zeile je Partie)


def _init_progress_queue(q) -> None:
    global _PROGRESS_QUEUE
    _PROGRESS_QUEUE = q


def _play_block(job: dict) -> list[dict]:
    """Spielt EINEN Seed-Block in einem eigenen Prozess, mit eigenen Workern.

    PARALLELISIERT WIRD AUSSEN, nicht innen: das Protokoll ist je Worker
    seriell (eine Anfrage, eine Antwort), also bringt es nichts, einen Worker
    von mehreren Partien gleichzeitig befragen zu lassen. Partien sind
    dagegen voneinander unabhaengig -- jeder Prozess bekommt deshalb seinen
    eigenen Worker (bzw. sein eigenes Paar) und einen Ausschnitt der Seeds.

    KOSTEN, die man kennen muss: je Block startet ein eigener Worker-Prozess
    und laedt sein Wheel (bei Netz-Artefakten zusaetzlich das ONNX). Bei sehr
    wenigen Partien je Block frisst das den Gewinn wieder auf -- die
    Blockaufteilung unten haelt deshalb einen Mindest-Block ein.

    Der Handshake und der Golden-Selbsttest laufen NICHT hier, sondern EINMAL
    im Elternprozess. Sie pruefen das Artefakt, nicht den Block; je Block
    wiederholt waeren sie reine Wartezeit -- und ein Selbsttest, der in Block 3
    rot wird, waere ohnehin zu spaet.
    """
    import mosaic_rust as mr  # im Kind importieren (spawn-sicher)

    worker = WorkerProc(Path(job["worker_python"]), Path(job["worker_script"]),
                        Path(job["artifact_dir"]), job["sims_worker"],
                        job["c_puct_worker"])
    worker_a = None
    if job["artifact_dir_a"]:
        worker_a = WorkerProc(Path(job["worker_python_a"]), Path(job["worker_script_a"]),
                              Path(job["artifact_dir_a"]), job["sims_a"],
                              job["c_puct_a"])
    time.sleep(0.2)
    results = []
    try:
        # Schluessel wie beim Erzeuger unten (`dict(base, indexed_seeds=b)`).
        # Stand hier bis 2026-08-28 als "indizierte_seeds" -- jeder Lauf mit
        # --workers > 1 starb im Kindprozess an einem KeyError; der serielle
        # Pfad benutzt diese Funktion nicht und hat es deshalb nie gezeigt.
        for i, seed in job["indexed_seeds"]:
            first_player, board_a = seating(i, job["start_rule"])
            external_list = []
            if job["externe_b"]:
                external_list.append(1 - board_a)
            if job["externe_a"]:
                external_list.append(board_a)
            g = play_one_game(
                mr, worker, worker_a, job["model_a"], job["spec_a"],
                job["sims_a"], job["c_puct_a"], job["artefakt_modell"],
                tuple(job["names"]), first_player, seed, board_a,
                external_sides=external_list,
                heuristic_a=job["heuristic_a"],
                force_start_slot_artifact=job["force_start_slot_artifact"],
            )
            # Der Index reist MIT: die Bloecke kommen in beliebiger
            # Reihenfolge zurueck, die Ergebnisliste muss aber der Seed-Folge
            # entsprechen (sonst stimmt jede spaetere Paarung nicht mehr).
            g["_index"] = i
            results.append(g)
            if _PROGRESS_QUEUE is not None:
                _PROGRESS_QUEUE.put((seed, list(g["scores"]), g["winner"], board_a))
            else:
                print(f"[referee] Partie {i + 1} seed={seed}: {g['scores']} "
                      f"winner={g['winner']} steps={g['steps']}", file=sys.stderr, flush=True)
    finally:
        worker.close()
        if worker_a:
            worker_a.close()
    return results


def seating(index: int, start_rule: str) -> tuple[int, int]:
    """(first_player, board_a) der Partie `index`; gepaarte Laeufe geben je Seed zwei Partien hintereinander.

    `paired` wie in den Netz-Arenen: das Brett wechselt je Partie, der beginnende Platz erst je Paar, also beginnt in
    jedem Paar jede Seite einmal. `side_a` ist das Verhalten bis 2026-12-26: Brett und Beginner wechselten gemeinsam,
    dadurch begann IMMER Seite A. Nur noch fuer Laeufe, die mit alten Artefakten gepaart gelesen werden.
    """
    board_a = index % 2
    return (board_a if start_rule == "side_a" else (index // 2) % 2), board_a


def play_one_game(
    mr,
    worker: WorkerProc,
    # Ist gesetzt, wenn auch die A-Seite ein gefrorenes Artefakt ist. Dann
    # laeuft die Partie ARTEFAKT gegen ARTEFAKT, moeglicherweise auf zwei
    # verschiedenen Wheels -- der Fall, fuer den die Prozess-Isolation aus
    # par.8 ueberhaupt gebaut wurde (zwei Engine-Versionen passen nicht in
    # einen Prozess). `model_a`/`spec_a` sind dann unbenutzt.
    worker_a: WorkerProc | None,
    model_a: str | None,
    spec_a: str | None,
    sims_a: int,
    c_puct_a: float,
    artifact_model: str | None,
    names: tuple[str, str],
    first_player: int,
    seed: int,
    board_a: int,
    # Seiten, die ihre Startsetzung und ihr Tiling SELBST entscheiden. Leer =
    # Bestandsverhalten (der Referee loest beides auf), und das bleibt der
    # Default fuer Netz-Artefakte aus Welle 3.
    external_sides=None,
    # Seite A draftet netzlos als lebende hv1-Heuristik (siehe Modul-Doc).
    heuristic_a: bool = False,
    # Erzwungener Startkuppel-Slot der Artefakt-Seite, 0..8; None = Bestand.
    force_start_slot_artifact: int | None = None,
) -> dict:
    external_sides = external_sides or []
    # Die Namen MIT dem Brett tauschen. `wins_a` rechnet korrekt ueber
    # `board_a`, die Namen gingen aber ungetauscht hinein -- bei `board_a == 1`
    # sass die A-Seite auf dem Brett, das im Log den B-Namen trug. Fuer die
    # blosse Sieg-Zaehlung war das folgenlos; sobald jemand die Log-NAMEN
    # auswertet (Kennzahlen je Seite, tools/anchor_arena.py), vertauscht es die
    # Seiten. Gefunden am 2026-08-26 an einem Margin, der dem Siegverhaeltnis
    # widersprach.
    names_in_game = names if board_a == 0 else (names[1], names[0])
    rg = mr.RefereeGame(names_in_game, first_player, seed, None)
    board_b = 1 - board_a
    model_p0 = model_a if board_a == 0 else artifact_model
    model_p1 = model_a if board_a == 1 else artifact_model
    # PREREG_start_dome_choice.md par.9c: die Spec der IN-PROCESS-Seite (A)
    # an `advance_to_decision` reichen, damit sie ihre Startsetzung SUCHEN
    # kann, falls die Spec `start_by_search == 1` traegt. Nur fuer eine Seite
    # mit Netz: eine netzlose hv1-Seite (`heuristic_a`) und eine Seite, die
    # ihre Zuege ohnehin extern trifft (`worker_a`), behalten die Handregel --
    # und der Anker behaelt sie damit IMMER. Die Artefakt-Seite entscheidet
    # ihre Startsetzung ohnehin selbst (`ask_start_placement`), auf ihrem
    # eigenen Wheel. Traegt `spec_a` das Feld nicht (jede Spec von heute),
    # aendert sich nichts: die Engine loest die Spec dann nur auf und legt wie
    # bisher per Handregel.
    _inprocess_net_a = worker_a is None and not heuristic_a and model_a
    start_spec_p0 = spec_a if (_inprocess_net_a and board_a == 0) else None
    start_spec_p1 = spec_a if (_inprocess_net_a and board_a == 1) else None

    def worker_for(pi: int) -> WorkerProc:
        """Der Worker der Seite `pi`.

        Mit zwei Artefakten haengt an JEDER Anfrage, WELCHE Seite gefragt
        wird -- die Seiten haben verschiedene Specs und moeglicherweise
        verschiedene Wheels. Eine feste Zuordnung auf `worker` waere der
        stille Fehler, bei dem ein Agent die Zuege des anderen bekommt.
        """
        if pi == board_a:
            if worker_a is None:
                raise RuntimeError(
                    f"Seite {pi} ist in-process, wurde aber extern gefragt -- "
                    "Widerspruch zwischen `externe_seiten` und der Besetzung.")
            return worker_a
        return worker
    guard = 0
    worker_calls_this_game = 0
    worker_wait_s = 0.0
    while True:
        guard += 1
        if guard > 100_000:
            raise RuntimeError("Referee: Schritt-Limit ueberschritten (Haenger-Verdacht).")
        # `externe_seiten`: die gefrorene Seite entscheidet Startsetzung und
        # Tiling SELBST -- aber NUR, wenn ihr Worker das erweiterte Protokoll
        # kennt (Manifest-Feld `typ`, gesetzt seit 2026-08-26).
        #
        # Ein Welle-3-Netz-Artefakt bringt sein EIGENES, aelteres Wheel und
        # seinen eigenen Worker mit; der ignoriert ein `kind`-Feld und
        # antwortete auf eine Tiling-Anfrage mit einer Drafting-Aktion. Der
        # Treiber wuerde `step` erwarten und mit KeyError sterben -- ein
        # Regressionsschaden an genau dem Pfad, der seit par.8f gruen ist.
        # Fuer solche Artefakte bleibt es beim Bestandsverhalten: der Referee
        # loest Platzierung und Startsetzung selbst auf. Das ist fuer ein Netz
        # auch inhaltlich richtig, seine Identitaet ist das ONNX.
        status = rg.advance_to_decision(
            model_p0, model_p1, external_sides, start_spec_p0, start_spec_p1, sims_a)
        if status == "game_over":
            rg.finalize_scoring()
            break
        if status == "tiling":
            pi_t = rg.current_player()
            rg.tiling_apply_external(json.dumps(worker_for(pi_t).ask_tiling(rg.state_json())))
            continue
        if status == "start_placement":
            # `pending_start_placement_player()`, NICHT `current_player()`:
            # in dieser Phase kann der Nicht-Starter zuerst dran sein.
            pi_start = rg.pending_start_placement_player()
            # Nur die ARTEFAKT-Seite bekommt den Zwang. Bei einem einzigen
            # Artefakt ist das die Seite, die nicht `board_a` ist; mit einem
            # zweiten Artefakt waere die Zuordnung nicht mehr eindeutig, und
            # `main()` verweigert die Kombination deshalb vorher.
            if force_start_slot_artifact is not None and pi_start != board_a:
                placement = forced_start_placement_live(
                    mr, rg, pi_start, force_start_slot_artifact)
            else:
                placement = worker_for(pi_start).ask_start_placement(
                    rg.state_json(), pi_start, rg.game_seed())
            rg.start_placement_apply_external(json.dumps(placement))
            continue
        if status == "stuck":
            raise RuntimeError(
                f"Referee: Deadlock (advance_to_decision='stuck') bei steps={rg.steps()}, "
                f"phase={rg.phase()} -- Diagnose noetig, kein stiller Fallback."
            )
        cur = rg.current_player()
        if cur == board_a and worker_a is None and heuristic_a:
            # Netzlose lebende hv1: `drafting_decide_and_apply_inprocess`
            # verlangt einen Modellpfad (referee.rs:689-691), taugt hier also
            # nicht. Gleiche Auswahl wie `HeuristicArenaAgent::decide`
            # (referee.rs:149-169), gleicher Seed-Pfad wie der Worker
            # (`pending_search_seed`), gleiche Legalitaetspruefung beim
            # Zurueckreichen (`drafting_apply_external`).
            resp = json.loads(mr.heuristic_arena_choice_state_json(
                rg.state_json(), sims_a, c_puct_a, rg.pending_search_seed(), spec_a))
            rg.drafting_apply_external(json.dumps(resp["action"]))
        elif cur == board_a and worker_a is None:
            rg.drafting_decide_and_apply_inprocess(model_a, spec_a, sims_a, c_puct_a)
        elif cur == board_a:
            action, _v = worker_a.ask(rg.state_json(), rg.pending_search_seed())
            rg.drafting_apply_external(json.dumps(action))
        else:
            # PER-ENTSCHEIDUNG-Protokoll (par.8d): EINE Anfrage = EINE
            # Drafting-Entscheidung. `advance_to_decision` ist billig, wenn
            # nichts aufzuloesen ist (kehrt sofort mit "drafting" zurueck) --
            # der Aussenschleife ueberlaesst deshalb JEDEN einzelnen Schritt
            # eines mehrstufigen Kuppel-/Stapel-Zugs (Peek, Stapel-Slot,
            # Rotation) derselben Behandlung wie eine neue Entscheidung,
            # keine Sonderbehandlung nach Aktionstyp.
            seed_for_worker = rg.pending_search_seed()
            state_json = rg.state_json()
            before_calls = worker.n_calls
            before_wait = worker.total_wait_s
            action, _value = worker.ask(state_json, seed_for_worker)
            worker_calls_this_game += worker.n_calls - before_calls
            worker_wait_s += worker.total_wait_s - before_wait
            rg.drafting_apply_external(json.dumps(action))
    scores = rg.scores()
    # ES GIBT KEIN REMIS (Nutzer-Hinweis 2026-08-31, Regel geprueft an
    # game.rs::determine_winner): bei Punktgleichstand gewinnt, wer den
    # Startspielerstein zuletzt genommen hat. Bis hierher hat diese Stelle
    # `-1` gemeldet und die Partie als Remis gezaehlt -- in der Anker-Kante
    # v23-b01 traf das 3 von 150 Partien, alle drei gehen an Seite A.
    # `players[].marker` taugt fuer den Tie-Break NICHT (score_penalty loescht
    # es bei JEDER Rundenwertung); massgeblich ist `first_player_next_round`,
    # das der Zustand mitfuehrt (serialize.rs:287, ueber state_to_json_exact
    # auch in `state_json()`). Genau diese Verwechslung hat 2026-07-27 schon
    # das Endergebnis-Modal der GUI falsch anzeigen lassen.
    if scores[0] > scores[1]:
        winner = 0
    elif scores[1] > scores[0]:
        winner = 1
    else:
        winner = int(json.loads(rg.state_json())["first_player_next_round"])
    log = rg.full_log()
    record = {
        "scores": list(scores),
        "winner": winner,
        "steps": rg.steps(),
        "seed": seed,
        "first_player": first_player,
        "board_a": board_a,
        "worker_calls": worker_calls_this_game,
        "worker_wait_s": worker_wait_s,
        "log": log,
    }
    if force_start_slot_artifact is not None:
        # Die Namen reisen MIT dem Brett (`names_in_game` oben), der Name der
        # Artefakt-Seite ist deshalb immer `names[1]`, unabhaengig von
        # `board_a`. Beleg der Erzwingung, nicht Dekoration.
        record["start_slot_artifact"] = realised_start_slot(log, names[1])
        record["start_slot_forced"] = force_start_slot_artifact
        record["board_artifact"] = 1 - board_a
    return record


def worker_script_for(manifest: dict, artifact_dir: Path) -> Path:
    """Worker-Skript eines Artefakts: per Default das heutige
    `tools/frozen_champion_worker.py`; traegt das Manifest `worker_script.file`,
    dann DIESE Datei aus dem Artefakt-Verzeichnis. Anlass 2026-09-12: das
    v21-Artefakt (Wheel wave3g vom 2026-08-24) kennt `FrozenWorkerEngine` nur
    mit zwei Argumenten und kein `kind`-Protokoll; der heutige Worker startet
    darauf nicht (Broken Pipe beim ersten Request). Das Skript des
    Einfriertags liegt deshalb im Artefakt und wird hier bevorzugt."""
    entry = manifest.get("worker_script")
    if isinstance(entry, dict) and entry.get("file"):
        cand = artifact_dir / entry["file"]
        if not cand.exists():
            raise SystemExit(f"Manifest nennt worker_script {entry['file']!r}, aber {cand} fehlt.")
        print(f"[referee] Worker-Skript aus dem Artefakt: {cand.name}", file=sys.stderr)
        return cand
    return REPO / "tools" / "frozen_champion_worker.py"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--artifact-dir", required=True)
    ap.add_argument("--model-a", default=None,
                    help="Modellpfad fuer Seite A (aktuelle Engine, in-process). "
                         "Entfaellt bei --artifact-dir-a.")
    ap.add_argument("--artifact-dir-a", default=None,
                    help="Seite A ist ebenfalls ein gefrorenes Artefakt (eigener Worker, "
                         "eigenes Wheel). Damit spielen zwei Artefakte GEGENEINANDER -- der "
                         "Fall, fuer den die Prozess-Isolation gebaut wurde.")
    ap.add_argument("--heuristic-a", action="store_true",
                    help="Seite A spielt netzlos die LEBENDE hv1-Heuristik (kein ONNX, kein "
                         "Artefakt). Drafting ueber heuristic_arena_choice_state_json, Tiling "
                         "und Startsetzung loest der Referee auf -- beides hv1-verdrahtet.")
    ap.add_argument("--force-start-slot-artifact", type=int, default=None,
                    help="Erzwingt den Startkuppel-Slot der ARTEFAKT-Seite (0..8 = row*3+col). "
                         "Gerechnet wird die Setzung dann auf dem LEBENDEN Wheel (der Worker "
                         "kennt den Knopf nicht) -- Platte und Rotation kommen damit aus der "
                         "hv1-Handregel, ein benannter Konfund (siehe Modul-Doc).")
    ap.add_argument("--spec-a", default=None, help="Such-Spec fuer Seite A (None = SearchConfig::from_env())")
    ap.add_argument("--sims-a", type=int, default=400)
    ap.add_argument("--c-puct-a", type=float, default=1.5)
    ap.add_argument("--sims-worker", type=int, default=400)
    ap.add_argument("--c-puct-worker", type=float, default=1.5)
    ap.add_argument("--n-games", type=int, default=8)
    ap.add_argument("--seeds", default=None, help="Kommagetrennte Liste; sonst n_games ab --seed-base")
    ap.add_argument("--seed-base", type=int, default=900001)
    ap.add_argument("--force-cross-era", action="store_true")
    ap.add_argument("--skip-golden", action="store_true", help="NUR fuer Debug -- Abnahme braucht den Golden-Test")
    ap.add_argument("--workers", type=int, default=1,
                    help="gleichzeitige Referee-Prozesse. Partien sind unabhaengig; je Prozess "
                         "startet ein eigener Worker (bzw. ein Paar). 1 = seriell wie bisher.")
    ap.add_argument("--start-rule", choices=("paired", "side_a"), default="paired",
                    help="paired: in jedem Paar beginnt jede Seite einmal. side_a: immer Seite A (Stand bis 2026-12-26)")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()

    if args.force_start_slot_artifact is not None:
        if not 0 <= args.force_start_slot_artifact <= 8:
            raise SystemExit(
                f"--force-start-slot-artifact={args.force_start_slot_artifact} liegt nicht in "
                "0..8 (Slot-Index row*3+col des 3x3-Kuppelrasters).")
        if args.artifact_dir_a:
            raise SystemExit(
                "--force-start-slot-artifact zusammen mit --artifact-dir-a ist nicht definiert: "
                "bei ZWEI Artefakten ist 'die Artefakt-Seite' nicht eindeutig. Kein stiller "
                "Ersatz -- die Messung muesste sagen, WESSEN Slot erzwungen wird.")

    artifact_dir = Path(args.artifact_dir).resolve()
    manifest = load_manifest(artifact_dir)
    is_heuristic = manifest.get("typ") == "heuristik"
    # Welle-3-Netz-Artefakte tragen ihren Interpreter im Manifest. Ein
    # Heuristik-Artefakt tut das nicht -- seine venv wird bei Bedarf gebaut
    # (verify_frozen_heuristic.py --build-venv) und ist bewusst nicht
    # versioniert.
    if "worker_python" in manifest:
        worker_python = artifact_dir / manifest["worker_python"]["interpreter_relative"]
    else:
        own = [artifact_dir / "venv/Scripts/python.exe", artifact_dir / "venv/bin/python"]
        found = next((p for p in own if p.exists()), None)
        if found is None:
            # KEIN stiller Rueckfall: das Artefakt auf dem AKTUELLEN Wheel zu
            # fahren beantwortet die Drift-Frage, nicht die Konservierungs-
            # Frage. Beides ist nuetzlich, aber es sind verschiedene Fragen,
            # und ein Bericht, der sie vermengt, ist wertlos.
            raise SystemExit(
                f"Keine venv in {artifact_dir}. Anlegen mit:\n"
                f"  python tools/verify_frozen_heuristic.py --artifact-dir {artifact_dir} "
                f"--build-venv\n"
                "Ohne sie liefe das Artefakt auf dem heutigen Wheel -- das waere ein "
                "Drift-Test, kein Match gegen den eingefrorenen Agenten.")
        worker_python = found
    worker_script = worker_script_for(manifest, artifact_dir)

    sys.path.insert(0, str(REPO))
    # Entity-Seite (Seiten-Felder in einer Spec): native Inferenz wie in den Arenen. Die Umgebung
    # wirkt auf beide Seiten gleich, und die Worker-Kinder erben sie (Popen ohne env=). Fuer 2D-Specs
    # ein No-Op.
    import champion_gui_spec
    _side_specs = [args.spec_a, str(artifact_dir / "spec.json")]
    if args.artifact_dir_a:
        _side_specs.append(str(Path(args.artifact_dir_a) / "spec.json"))
    for hit in champion_gui_spec.apply_entity_native_for_spec_files(_side_specs):
        print(f"[referee] {hit} (Spec traegt Seiten-Felder)", file=sys.stderr)
    import mosaic_rust as mr

    handshake = static_handshake(manifest, args.force_cross_era)
    print(f"[referee] Handshake: {handshake}", file=sys.stderr)

    if not args.artifact_dir_a and not args.model_a and not args.heuristic_a:
        raise SystemExit(
            "Seite A ist unbesetzt: entweder --model-a (aktuelle Engine, in-process), "
            "--heuristic-a (lebende hv1, netzlos) oder --artifact-dir-a (zweites "
            "gefrorenes Artefakt).")
    if args.heuristic_a and (args.model_a or args.artifact_dir_a):
        raise SystemExit(
            "--heuristic-a ist mit --model-a/--artifact-dir-a unvereinbar: Seite A ist "
            "entweder netzlose Heuristik ODER ein Netz/Artefakt.")

    worker = WorkerProc(worker_python, worker_script, artifact_dir, args.sims_worker, args.c_puct_worker)
    time.sleep(0.2)  # Worker-Startzeit (Modell laden) -- erste Anfrage wartet ohnehin, reine Kulanz

    # --- Seite A als zweites Artefakt (optional)
    worker_a = None
    manifest_a = None
    artifact_dir_a = None
    if args.artifact_dir_a:
        artifact_dir_a = Path(args.artifact_dir_a).resolve()
        manifest_a = load_manifest(artifact_dir_a)
        # DIESELBEN Tore wie fuer die B-Seite. Ein zweites Artefakt ohne
        # Handshake und ohne Golden-Selbsttest waere die Haelfte der Zusage:
        # die Verweigerung bei Aera-Mismatch ist genau das, was die Leiter
        # zusammenhaelt.
        handshake_a = static_handshake(manifest_a, args.force_cross_era)
        print(f"[referee] Handshake A: {handshake_a}", file=sys.stderr)
        own_a = [artifact_dir_a / "venv/Scripts/python.exe", artifact_dir_a / "venv/bin/python"]
        py_a = next((q for q in own_a if q.exists()), None)
        if "worker_python" in manifest_a:
            py_a = artifact_dir_a / manifest_a["worker_python"]["interpreter_relative"]
        if py_a is None:
            worker.close()
            raise SystemExit(
                f"Keine venv in {artifact_dir_a}. Anlegen mit:" + chr(10) +
                f"  python tools/verify_frozen_heuristic.py --artifact-dir {artifact_dir_a} "
                "--build-venv")
        if not args.skip_golden and manifest_a.get("typ") == "heuristik":
            try:
                golden_selftest_heuristic(py_a, artifact_dir_a, REPO)
            except SystemExit:
                worker.close()
                raise
        worker_script_a = worker_script_for(manifest_a, artifact_dir_a)
        worker_a = WorkerProc(py_a, worker_script_a, artifact_dir_a, args.sims_a, args.c_puct_a)
        time.sleep(0.2)

    golden_mismatches = []
    if not args.skip_golden and is_heuristic:
        try:
            golden_selftest_heuristic(worker_python, artifact_dir, REPO)
        except SystemExit:
            worker.close()
            raise
    elif not args.skip_golden:
        golden_probe = json.loads((artifact_dir / "golden_probe.json").read_text(encoding="utf-8"))
        golden_mismatches = golden_selftest(worker, golden_probe)
        if golden_mismatches:
            worker.close()
            raise SystemExit(
                f"GOLDEN-SELBSTTEST ROT: {len(golden_mismatches)}/{golden_probe['n_probes'] if 'n_probes' in golden_probe else len(golden_probe['probes'])} "
                f"Abweichungen. Verweigert (par.8: 'faengt, was Versions-Stempel nicht sehen'). "
                f"Details: {json.dumps(golden_mismatches, ensure_ascii=False)[:2000]}"
            )
        print(f"[referee] Golden-Selbsttest gruen: {len(golden_probe['probes'])} Sonden, 0 Abweichungen.", file=sys.stderr)

    if args.seeds:
        seeds = [int(s) for s in args.seeds.split(",")]
    else:
        seeds = [args.seed_base + i for i in range(args.n_games)]

    # "EngineA" bleibt der Name der Seite A auch bei --heuristic-a: ein
    # Verbraucher liest ihn woertlich (tools/anchor_arena.py:151). Ein
    # schoenerer Name waere ein stiller Bruch dort.
    # Netz-Artefakte tragen kein Feld `artefakt`; der Verzeichnisname
    # unterscheidet dann die Seiten (beide v35-b16-Artefakte haben denselben
    # `champion`).
    names = ((manifest_a.get("artefakt") or artifact_dir_a.name) if manifest_a else "EngineA",
             manifest.get("artefakt") or manifest.get("champion") or "ArtefaktB")
    # Nur Artefakte, deren Worker das erweiterte Protokoll kennt, entscheiden
    # Startsetzung und Tiling selbst. Das Manifest-Feld `typ` gibt es seit
    # 2026-08-26; ein Welle-3-Netz-Artefakt hat es nicht und bleibt beim
    # Bestandsverhalten -- sein Worker laeuft auf einem aelteren Wheel und
    # wuerde eine Tiling-Anfrage als Drafting missverstehen.
    # Eine Heuristik MUSS ihre Platzierung selbst entscheiden -- sonst kachelt
    # sie ueber den auf `hv1` verdrahteten Referee-Pfad und ist ein anderer
    # Spieler als der eingefrorene. Kann ihr Wheel das nicht, wird verweigert.
    kinds = set((manifest.get("protokoll") or {}).get("kinds") or [])
    if is_heuristic and not {"tiling", "start_placement"} <= kinds:
        worker.close()
        raise SystemExit(
            f"Artefakt {artifact_dir.name} deklariert das erweiterte Protokoll nicht "
            f"(protokoll.kinds={sorted(kinds) or 'fehlt'}).\n"
            "Sein Wheel stammt aus der Zeit vor Bausteinen 3/4 und kann Platzierung und "
            "Startsetzung nicht selbst entscheiden. Es hier trotzdem zu fahren hiesse, es "
            "ueber den auf `hv1` verdrahteten Referee-Pfad kacheln zu lassen -- also gegen einen "
            "ANDEREN Spieler zu messen als den eingefrorenen.\n"
            "Abhilfe: das Artefakt mit dem heutigen Wheel neu einfrieren.")
    # Netz-Artefakte (2026-12-19, PREREG_entity_net_tiling.md par.4i-h-11; Nutzer: "Ganz sauber waere ein
    # Worker, der auch Tiling und Startsetzung selbst entscheidet. -- bau das auch gleich ein"): deklariert das
    # Manifest das erweiterte Protokoll, entscheidet auch ein Netz-Artefakt Tiling und Startsetzung auf
    # seinem EIGENEN Wheel (`FrozenWorkerEngine.tiling/start_placement`, mit dem einmal geladenen Netz und
    # seiner Spec). Ohne Deklaration bleibt das Bestandsverhalten (Referee loest beides mit dem aktuellen
    # Wheel auf); dann ist nur das Drafting eingefroren.
    external_sides_active = is_heuristic or {"tiling", "start_placement"} <= kinds
    if args.force_start_slot_artifact is not None and not (external_sides_active and is_heuristic):
        worker.close()
        raise SystemExit(
            "--force-start-slot-artifact greift nur, wenn die Artefakt-Seite ihre Startsetzung "
            "SELBST entscheidet (Heuristik-Artefakt mit erweitertem Protokoll). Bei einem "
            "Netz-Artefakt loest der Referee sie auf, und der Schalter waere still wirkungslos.")
    # Auch die A-Seite entscheidet selbst, wenn sie ein protokollfaehiges
    # Heuristik-Artefakt ist. Sonst kachelte SIE ueber den auf `hv1`
    # verdrahteten Referee-Pfad -- derselbe Fehler, nur auf der anderen Seite.
    kinds_a = set(((manifest_a or {}).get("protokoll") or {}).get("kinds") or [])
    a_is_heuristic = (manifest_a or {}).get("typ") == "heuristik"
    if a_is_heuristic and not {"tiling", "start_placement"} <= kinds_a:
        worker.close()
        if worker_a:
            worker_a.close()
        raise SystemExit(
            f"Artefakt A {artifact_dir_a.name} deklariert das erweiterte Protokoll nicht "
            f"(protokoll.kinds={sorted(kinds_a) or 'fehlt'}). Neu einfrieren.")
    # Wie Seite B: auch ein NETZ-Artefakt auf Seite A entscheidet Tiling und Start selbst, wenn sein Manifest
    # das erweiterte Protokoll deklariert (Nutzer 2026-12-19, Kante Oktober- gegen prewega-Tessa).
    external_sides_a_active = a_is_heuristic or (manifest_a is not None and {"tiling", "start_placement"} <= kinds_a)
    # Eine Heuristik hat kein `model.onnx`. Der Pfad wuerde zwar nie geladen
    # (fuer externe Seiten kehrt `advance_to_decision` vorher zurueck), aber
    # einen Pfad mitzugeben, der nicht existiert, ist eine Falle fuer den
    # naechsten Leser.
    artifact_model_path = None if is_heuristic else str(artifact_dir / "model.onnx")
    print(f"[referee] externe Platzierung/Startsetzung: "
          f"{'AN' if external_sides_active else 'aus (Netz-Artefakt ohne erweitertes Protokoll)'}", file=sys.stderr)
    if manifest_a is not None:
        print(f"[referee] Seite A externe Platzierung/Startsetzung: {'AN' if external_sides_a_active else 'aus'}", file=sys.stderr)
    # --- Blockaufteilung. Mindestens MIN_JE_BLOCK Partien je Prozess, sonst
    # frisst der Worker-Start (Wheel laden, bei Netzen zusaetzlich das ONNX)
    # den Gewinn wieder auf. Der Wert ist gesetzt, nicht hergeleitet: bei
    # gemessenen ~3,3 s je Partie und ~1-2 s Worker-Start ist ab vier Partien
    # je Block der Overhead unter 15 Prozent.
    MIN_JE_BLOCK = 4
    n_procs = max(1, min(args.workers, max(1, len(seeds) // MIN_JE_BLOCK)))
    indexed = list(enumerate(seeds))
    blocks = [indexed[k::n_procs] for k in range(n_procs)]
    blocks = [b for b in blocks if b]
    print(f"[referee] {len(seeds)} Partien auf {len(blocks)} Prozess(e)", file=sys.stderr)

    base = {
        "worker_python": str(worker_python), "worker_script": str(worker_script),
        "artifact_dir": str(artifact_dir), "sims_worker": args.sims_worker,
        "c_puct_worker": args.c_puct_worker,
        "artifact_dir_a": str(artifact_dir_a) if artifact_dir_a else None,
        "worker_python_a": str(py_a) if artifact_dir_a else None,
        "worker_script_a": str(worker_script_a) if artifact_dir_a else None,
        "model_a": args.model_a, "spec_a": args.spec_a,
        "sims_a": args.sims_a, "c_puct_a": args.c_puct_a,
        "artefakt_modell": artifact_model_path, "names": list(names),
        "externe_b": external_sides_active, "externe_a": external_sides_a_active,
        "heuristic_a": args.heuristic_a,
        "force_start_slot_artifact": args.force_start_slot_artifact,
        "start_rule": args.start_rule,
    }

    t_start = time.perf_counter()
    t_mono = time.monotonic()
    from arena_progress import SeedProgress
    # Anzeigename Seite A: Netzdatei ohne Endung, sonst der Log-Name (Heuristik, Artefakt A).
    label_a = (Path(args.model_a).stem.removeprefix("alphazero_") if args.model_a and names[0] == "EngineA"
               else names[0])
    progress = SeedProgress(seeds, block=5, names=(label_a, names[1]))
    if len(blocks) == 1:
        # Seriell im ELTERNPROZESS -- die bereits gestarteten Worker werden
        # weiterbenutzt, kein zweiter Start. Bestandsverhalten.
        games = []
        for i, seed in blocks[0]:
            first_player, board_a = seating(i, args.start_rule)
            external_list = []
            if external_sides_active:
                external_list.append(1 - board_a)
            if external_sides_a_active:
                external_list.append(board_a)
            g = play_one_game(
                mr, worker, worker_a, args.model_a, args.spec_a, args.sims_a,
                args.c_puct_a, artifact_model_path, names, first_player, seed, board_a,
                external_sides=external_list,
                heuristic_a=args.heuristic_a,
                force_start_slot_artifact=args.force_start_slot_artifact,
            )
            g["_index"] = i
            games.append(g)
            line = progress.add(seed, g["scores"], g["winner"], board_a)
            if line:
                print(line, file=sys.stderr, flush=True)
    else:
        # Die Eltern-Worker werden hier NICHT gebraucht -- jeder Kindprozess
        # bringt seine eigenen mit. Vorher schliessen, sonst laufen sie
        # waehrend der ganzen Serie leer mit.
        worker.close()
        if worker_a:
            worker_a.close()
        queue = mp.Queue()
        with mp.Pool(len(blocks), initializer=_init_progress_queue, initargs=(queue,)) as pool:
            pending = pool.map_async(_play_block, [dict(base, indexed_seeds=b) for b in blocks])
            received = 0
            while received < len(seeds):
                try:
                    item = queue.get(timeout=2 if not pending.ready() else 10)
                except Exception:  # queue.Empty: nach Ende der Serie nur noch Nachzuegler abwarten
                    if pending.ready():
                        break
                    continue
                received += 1
                line = progress.add(*item)
                if line:
                    print(line, file=sys.stderr, flush=True)
            parts = pending.get()
        games = [g for part in parts for g in part]

    # Reihenfolge wiederherstellen: die Bloecke kommen unsortiert zurueck,
    # jede spaetere Paarung haengt aber an der Seed-Folge.
    games.sort(key=lambda g: g["_index"])
    for g in games:
        g.pop("_index", None)
    total_move_count = sum(g["steps"] for g in games)

    elapsed = time.perf_counter() - t_start
    worker.close()
    if worker_a:
        worker_a.close()

    # Repo-relativ statt absolut (Codepflege-Audit Befund 25, oeffentliches
    # Repo: keine Rechnerstruktur in getrackten Artefakten). Reines
    # Provenienz-Feld, kein Leser loest darueber Pfade auf.
    try:
        _artifact_dir_rel = str(Path(artifact_dir).resolve().relative_to(REPO)).replace("\\", "/")
    except ValueError:
        _artifact_dir_rel = str(artifact_dir)
    result = {
        "artifact_dir": _artifact_dir_rel,
        # `champion` gibt es nur bei Netz-Artefakten, eine Heuristik traegt
        # `artefakt`. Beide mitschreiben, statt eines davon zu erzwingen --
        # das Artefakt beschreibt sich selbst, der Bericht verbiegt es nicht.
        "champion": manifest.get("champion"),
        "artefakt": manifest.get("artefakt"),
        "typ": manifest.get("typ", "netz"),
        "seite_a": ({"artefakt": manifest_a.get("artefakt"), "typ": manifest_a.get("typ"),
                     "artifact_dir": str(args.artifact_dir_a), "champion": manifest_a.get("champion")}
                    if manifest_a
                    else {"modell": args.model_a,
                          "typ": "lebende hv1-Heuristik (netzlos)" if args.heuristic_a
                                 else "aktuelle Engine"}),
        "namen": {"seite_a": names[0], "artefakt": names[1]},
        "handshake": handshake,
        "force_cross_era": args.force_cross_era,
        "heuristic_a": args.heuristic_a,
        # N oder null. Steht im Ergebnis, damit ein Leser die Erzwingung nicht
        # aus den Partie-Records erraten muss (Lauf-Manifest gegen Referenz).
        "force_start_slot_artifact": args.force_start_slot_artifact,
        "golden_selftest": {"ran": not args.skip_golden, "mismatches": golden_mismatches},
        "model_a": args.model_a,
        "spec_a": args.spec_a,
        "sims_a": args.sims_a,
        "c_puct_a": args.c_puct_a,
        "sims_worker": args.sims_worker,
        "c_puct_worker": args.c_puct_worker,
        "n_games": len(seeds),
        # Fehlt das Feld, stammt der Lauf von vor dem 2026-12-26 und Seite A begann immer.
        "start_rule": args.start_rule,
        "seeds": seeds,
        "elapsed_s": elapsed,
        "total_steps": total_move_count,
        "s_per_step": elapsed / total_move_count if total_move_count else None,
        "games": games,
    }
    wins_a = sum(1 for g in games if g["winner"] == g["board_a"])
    wins_b = sum(1 for g in games if g["winner"] == (1 - g["board_a"]))
    draws = sum(1 for g in games if g["winner"] == -1)
    result["wins_a"] = wins_a
    result["wins_b"] = wins_b
    result["draws"] = draws

    # CLAUDE.md ("Laufzeiten messen, nicht schaetzen", 2026-08-25): der
    # `laufzeit`-Pflichtblock. Nachgezogen 2026-09-25 -- bis dahin trug dieses
    # Artefakt nur `elapsed_s`, und betroffen war damit JEDE Anker- und
    # Champion-2-Kante jeder Promotion.
    #
    # ZWEI Startmarken, und das ist kein Versehen: `t_start` ist ein
    # `perf_counter()`, der Helfer rechnet gegen `time.monotonic()`. Die beiden
    # Uhren haben verschiedene Epochen -- `t_start` hier hineinzureichen ergaebe
    # eine stille Unsinnszahl statt eines Fehlers. `elapsed_s` bleibt
    # unveraendert an seiner Uhr.
    #
    # `cpu_s` bleibt null: die Last der Gegenseite liegt in den Worker-
    # PROZESSEN, und `time.process_time()` summiert Kindprozesse nicht mit
    # (Begruendung im Modul-Docstring von tools/runtime_block.py).
    _tools_dir = str(REPO / "tools")
    if _tools_dir not in sys.path:
        sys.path.insert(0, _tools_dir)
    from runtime_block import laufzeit_block

    result["laufzeit"] = laufzeit_block(
        t_mono, cpu_start=None, threads=args.workers, n_games=len(seeds)
    )

    # Name aus dem Artefakt, nicht aus einem Feld, das nur eine Sorte kennt:
    # ein Heuristik-Manifest hat kein `champion`, die Datei hiess deshalb
    # `..._None.json`.
    identifier = manifest.get("champion") or manifest.get("artefakt") or artifact_dir.name
    out_path = Path(args.out) if args.out else REPO / "evaluations" / f"frozen_referee_match_{identifier}.json"
    out_path.write_text(json.dumps(result, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"[referee] fertig: {wins_a} A / {wins_b} B / {draws} Remis, geschrieben nach {out_path}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
