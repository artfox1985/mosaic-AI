"""Knopf-Baustein des Self-Play: der Knopf-Satz als ein Objekt, seine Pruefung
und der Export in die Worker-Umgebung.

Hier liegt, was `self_play.py` frueher in `generate_data` und
`_worker_run_chunk` selbst trug:

- `SelfPlayKnobs`: die ~28 Knopf-Parameter eines Laufs als EIN eingefrorenes,
  picklebares Objekt (geht per `multiprocessing` spawn an den Chunk-Prozess).
- `resolve_knobs`: alle Vorab-Pruefungen eines Laufs in der alten Reihenfolge,
  mit den alten Meldungen (harte Fehler als `SystemExit`, Warnungen als
  `print`), Aufloesung von `--model`/`--label-model` gegen `models/`.
- `export_worker_env`: setzt die `MOSAIC_*`-Variablen des Worker-Prozesses,
  VOR `import mosaic_rust` (Rust liest sie per OnceLock).
- `start_banner`: die Startzeile des Laufs mit den Knopf-Staenden.
- `resolve_cli_knobs`: die Pruefungen nach dem Parsen der Kommandozeile.

Neue Self-Play-Arme gehoeren in einen EIGENEN Baustein (CLAUDE.md, "Ausfuehrungsdateien
wachsen nicht mit jedem Arm"): ein Feld in `SelfPlayKnobs`, ihre Pruefung und ihr
Export hier oder in einem eigenen Modul, in `self_play.py` nur die Option.
"""
from __future__ import annotations

import json
import os
from dataclasses import dataclass, replace

from config import MODELS_DIR
from retired_arms import retired_arm_env_error


@dataclass(frozen=True)
class SelfPlayKnobs:
    """Die Knopf-Parameter eines Self-Play-Laufs (Defaults = Bestandsverhalten).

    Ein Feld je Knopf; die Bedeutung steht je Knopf unten (frueher im Docstring
    von `_worker_run_chunk`). `seed_positions`, `heuristik_variante` und `spec`
    gehen als Rust-Argumente durch, die uebrigen setzt `export_worker_env` als
    Umgebungsvariablen.
    `tau_argmax_from_move` (PREREG_search_path_remeasurements.md, Messung 3):
    KEIN pyo3-Parameter -- Rust liest `MOSAIC_TAU_ARGMAX_FROM_MOVE` selbst
    per OnceLock-Env-Var (net_mcts::tau_argmax_from_move), gleiches Muster
    wie MOSAIC_GUMBEL_TOP_M/MOSAIC_FLOOR_SHAPING_W. Deshalb hier VOR dem
    `import mosaic_rust`, in DIESEM Subprozess gesetzt (jeder Chunk läuft in
    einem frischen `mp.Process`, der Prozess-weite OnceLock-Cache der
    Rust-Seite wird also pro Chunk neu initialisiert -- kein Stale-Value-
    Risiko über Chunks hinweg). `0` (Default) setzt den Wert explizit auf
    "0" -- Rust behandelt das identisch zu "ungesetzt" (AUS), siehe
    `tau_argmax_from_move`s `n>=1.0`-Prüfung.
    `spec` (PREREG_agent_encapsulation.md par.3/par.4 Punkt 4; von
    PREREG_implicit_minimax_backup.md par.3a fuer den Self-Play-Arm
    ausdruecklich verlangt): Pfad einer Such-Spec-Datei
    `models/<name>.spec.json`, EIN Spec fuer beide Seiten (beide Seiten SIND
    dasselbe Netz). `None` (Default) reicht `None` an pyo3 durch und damit
    `SearchConfig::from_env()` -- byte-identisches Bestandsverhalten. Nur im
    network-Modus wirksam (die anderen beiden Einstiege nehmen kein Spec).
    `deviate_*` (Weg C, PREREG_start_position_seeding.md par.9c): wie
    `tau_argmax_from_move` KEIN pyo3-Parameter -- Rust liest
    MOSAIC_DEVIATE_PROB / _CANDIDATES selbst per OnceLock
    (self_play.rs::deviate_prob und Geschwister), deshalb hier VOR dem
    `import mosaic_rust` in DIESEM Subprozess gesetzt (frischer mp.Process je
    Chunk -> kein Stale-Value-Risiko). `0.0` (Default) ist fuer Rust identisch
    zu "ungesetzt" (AUS, keine zusaetzliche Zufallszahl). WO abgewichen wird,
    ist seit 2026-09-07 kein Knopf mehr (par.9h): Runde und Index innerhalb
    der Runde kommen aus der gemessenen Verteilung, fest in self_play.rs
    (DEVIATE_ROUND_MASS / DEVIATE_DECAY).
    `action_temp` (PREREG_v25_window.md par.14, Arme S2/S5): wie die beiden
    oben KEIN pyo3-Parameter -- Rust liest MOSAIC_ACTION_TEMP selbst per
    OnceLock (net_mcts::action_temp_mode), deshalb hier VOR dem
    `import mosaic_rust` in DIESEM Subprozess gesetzt. `0` (Default) ist fuer
    Rust identisch zu "ungesetzt" (AUS, rohe Besuchszahlen, bitidentisch).
    `excursion_*` (Weg B, PREREG_start_position_seeding.md par.9f): wie
    `deviate_*` KEIN pyo3-Parameter -- Rust liest MOSAIC_EXCURSION_PROB /
    _PROFILE selbst per OnceLock (self_play.rs::excursion_prob
    und Geschwister), deshalb hier VOR dem `import mosaic_rust` gesetzt. Wie
    weit der Ausflug sampelt, ist seit 2026-09-07 kein Knopf mehr: er weicht
    an seinem ERSTEN Halbzug genau einmal ab und spielt danach argmax bis zum
    echten Partieende (unverzerrtes Wertziel, par.9a/par.17).
    `excursion_prob=0.0` (Default) ist fuer Rust identisch zu "ungesetzt"
    (AUS, kein Ausflug, keine zusaetzliche Zufallszahl, kein Zustands-Klon).
    `excursion_profile=None` (Default) laesst MOSAIC_EXCURSION_PROFILE
    UNGESETZT -- Rust faellt dann auf sein eigenes Default-Profil zurueck
    (ENVELOPE_PROFILE_DEFAULT), die Python-Seite muss die fuenf Zahlen also
    nicht kennen.
    `start_slot_random_p` (PREREG_start_dome_choice.md par.9b,
    PREREG_v29_window.md par.6b): wie die Knoepfe oben KEIN pyo3-Parameter --
    Rust liest MOSAIC_START_SLOT_RANDOM_P selbst per OnceLock
    (self_play.rs::start_slot_random_p), deshalb hier VOR dem
    `import mosaic_rust` in DIESEM Subprozess gesetzt. `0.0` (Default) ist
    fuer Rust identisch zu "ungesetzt" (AUS, keine zusaetzliche Zufallszahl,
    kein zusaetzliches Record-Feld). Wirkt in BEIDEN Modi -- die Streuung
    braucht kein Netz, sie ersetzt nur den Slot der Handregel.
    `tie_mirror_p` / `label_rng_split` / `excursion_reshuffle` (STATUS
    Fahrplan 3e; `PREREG_tie_mirror.md`, Code-Review 2026-09-26 #13/#14):
    dieselbe Bauform (OnceLock in Rust, Variable VOR `import mosaic_rust`),
    aber ANDERS als die Knoepfe oben nur gesetzt, wenn das Flag gegeben ist
    (`None`/`False` = Variable unberuehrt). Grund: vor diesen Flags wurden die
    drei Knoepfe nur ueber die Umgebung gesetzt; ein Aufruf ohne Flag muss sich
    darum genau wie bisher verhalten und eine geerbte Variable durchlassen.
    Die Doppelquelle (Flag UND abweichende geerbte Variable) faengt
    `generate_data` vor dem Start ab.
    `dome_dice` / `dome_dice_sims` (Klasse W, PREREG_asymmetric_selfplay.md
    par.2/par.3a): Wuerfel-Kuppelplatten auf einer Seite je Partie. Bauform wie
    `return_order_random_p` (OnceLock in Rust, Variable IMMER vor dem Import
    gesetzt, `0` = aus); eine abweichende geerbte Variable faengt
    `generate_data` vorher als Doppelquelle ab.
    Stoerer (Klasse S) und Exploiter-Gegner sind zurueckgebaut
    (PREREG_asymmetric_selfplay.md): der Worker setzt ihre Variablen nicht mehr,
    Rust liest bei ungesetzten Variablen den Default (aus); eine geerbte
    Variable ausser dem alten Default faengt `retired_arm_env_error` in
    `generate_data` ab.
    `tau_tiebreak_side` / `tau_tiebreak_q` (PREREG_asymmetric_selfplay.md
    par.5e1 Frage 3): Stichentscheid der tau-Zugwahl, mit Seitenknopf nur auf
    einer Seite je Partie. Beide Variablen IMMER gesetzt (Rust liest den
    Seitenknopf per OnceLock, den Modus ueber `SearchConfig::from_env` bzw. als
    Env-Default eines fehlenden Spec-Felds).
    `label_model` / `label_spec` / `label_sims` (DAgger-Lehrer,
    PREREG_entity_search_generations.md par.6): Lehrer-Netz, -Spec und -Sims;
    die drei Variablen IMMER gesetzt (leer = aus bzw. Default), Rust liest sie
    per OnceLock.
    `leaf_sample_k` (Blatt-Stichprobe der Suche,
    PREREG_entity_value_metric_validation.md par.7f): k Suchblaetter je Partie,
    `MOSAIC_LEAF_SAMPLE_K` IMMER gesetzt (0 = aus, bitgleich zum Bestand), Rust
    liest per OnceLock. Die Blatt-Records kommen als EIN Diagnoseobjekt
    (`leaf_sample_records`) im Rueckgabe-Array und gehen in eine eigene Datei
    `data/leafsample/leafsample_*.pkl`, nie in den Korpus.
    """

    pcr_full_prob: float | None = None
    pcr_cheap_sims: int = 150
    tau_argmax_from_move: int = 0
    seed_positions: str | None = None
    heuristik_variante: str = "hv1"  # konvention-ok: Feldname der pyo3-Signatur des eingefrorenen Wheels
    spec: str | None = None
    deviate_prob: float = 0.0
    deviate_candidates: int = 6
    action_temp: int = 0
    excursion_prob: float = 0.0
    excursion_profile: str | None = None
    start_slot_random_p: float = 0.0
    return_order_random_p: float = 0.0
    tie_mirror_p: float | None = None
    label_rng_split: bool = False
    excursion_reshuffle: bool = False
    excursion_kl_weight: bool = False
    dome_dice: bool = False
    dome_dice_sims: int = 600
    dome_dice_last_round: int = 4
    tau_tiebreak_side: bool = False
    tau_tiebreak_q: int = 0
    dome_dice_place_eps: float = 0.0
    dome_dice_prior_temp: float = 0.0
    label_model: str | None = None
    label_spec: str | None = None
    label_sims: int | None = None
    leaf_sample_k: int = 0


def _resolve_model_path(model: str, what: str) -> str:
    """Modellname gegen den models/-Ordner aufloesen (gilt fuer --model und
    --label-model). Reihenfolge (Kurzname genuegt, wie bei train.py --load):
    1. woertlicher Pfad, 2. models/<name>, 3. models/<name>.onnx,
    4. models/alphazero_<name>.onnx (z.B. --model v14b_best). Ein
    existierender expliziter Pfad bleibt, wie er ist."""
    from pathlib import Path
    candidates = [Path(model), MODELS_DIR / model,
                  MODELS_DIR / f"{model}.onnx",
                  MODELS_DIR / f"alphazero_{model}.onnx"]
    model_path = next((p for p in candidates if p.exists()), None)
    if model_path is None:
        raise SystemExit(
            f"❌ {what} nicht gefunden: '{model}', geprüft wurden: "
            + ", ".join(str(p) for p in candidates))
    if str(model_path) != model:
        print(f"🔎 {what} aufgelöst: {model} -> {model_path}")
    return str(model_path)


def resolve_knobs(mode: str, model: str | None,
                  knobs: SelfPlayKnobs) -> tuple[str | None, SelfPlayKnobs]:
    """Prueft den Knopf-Satz eines Laufs und loest die Modellpfade auf.

    Reihenfolge und Meldungen sind die der frueheren Pruefbloecke am Anfang von
    `generate_data`: die ERSTE verletzte Pruefung bricht ab (`SystemExit`),
    Warnungen laufen als `print`. Gibt `(model, knobs)` mit aufgeloesten Pfaden
    zurueck (`model` gegen `models/`, `label_model` ebenso)."""
    pcr_full_prob = knobs.pcr_full_prob
    tau_argmax_from_move = knobs.tau_argmax_from_move
    spec = knobs.spec
    deviate_prob = knobs.deviate_prob
    deviate_candidates = knobs.deviate_candidates
    action_temp = knobs.action_temp
    excursion_prob = knobs.excursion_prob
    start_slot_random_p = knobs.start_slot_random_p
    return_order_random_p = knobs.return_order_random_p
    tie_mirror_p = knobs.tie_mirror_p
    label_rng_split = knobs.label_rng_split
    excursion_reshuffle = knobs.excursion_reshuffle
    excursion_kl_weight = knobs.excursion_kl_weight
    dome_dice = knobs.dome_dice
    dome_dice_sims = knobs.dome_dice_sims
    dome_dice_last_round = knobs.dome_dice_last_round
    tau_tiebreak_side = knobs.tau_tiebreak_side
    tau_tiebreak_q = knobs.tau_tiebreak_q
    dome_dice_place_eps = knobs.dome_dice_place_eps
    dome_dice_prior_temp = knobs.dome_dice_prior_temp
    label_model = knobs.label_model
    label_spec = knobs.label_spec
    label_sims = knobs.label_sims
    leaf_sample_k = knobs.leaf_sample_k
    # PCR (Task #14): pcr_full_prob=None -> AUS (Bestandsverhalten). Aktiv nur
    # im network-Modus; Details siehe self_play.rs::play_net_self_play_game.
    # pcr_full_prob=0.0 ist der VALUE-ONLY-Modus (v20-Zwei-Klassen-Schwarm,
    # via --value-only gesetzt): JEDER Mehrfach-Aktions-Zug laeuft mit
    # pcr_cheap_sims und traegt `policy_target_valid=false` -- die Partie
    # liefert nur Value-Material (Ausgang + Bootstrap), keine Policy-Ziele.
    # Rust-seitig sauber definiert: `rng.random::<f64>() < 0.0` ist nie wahr
    # (self_play.rs::pcr_decide_full), kein Epsilon-Hack noetig.
    if pcr_full_prob is not None and not (0.0 <= pcr_full_prob <= 1.0):
        raise SystemExit(f"❌ --pcr-full-prob muss in [0,1] liegen (0 = value-only), ist {pcr_full_prob}.")
    # τ-Annealing (PREREG_search_path_remeasurements.md, Messung 3): wirkt nur im
    # netzgeführten Self-Play-Pfad (net_drafting_policy, siehe self_play.rs).
    # --mode mcts liest MOSAIC_TAU_ARGMAX_FROM_MOVE gar nicht -- kein Fehler,
    # nur ein wirkungsloses Flag, deshalb Warnung statt SystemExit.
    if tau_argmax_from_move < 0:
        raise SystemExit(f"❌ --tau-argmax-from-move darf nicht negativ sein, ist {tau_argmax_from_move}.")
    if tau_argmax_from_move and mode != "network":
        print(f"  ⚠️  --tau-argmax-from-move={tau_argmax_from_move} wirkt nur bei --mode network "
              f"(net_drafting_policy) -- bei --mode {mode!r} ist es ein No-Op.")
    # Weg C (PREREG_start_position_seeding.md par.9c, KataGo/Wu 2019 Anhang D):
    # in einem Anteil der Partien weicht GENAU EIN Drafting-Zug von der Suche
    # ab. Wirkt nur im netzgefuehrten Self-Play -- die Abweichung filtert die
    # gezogenen Kandidaten per NETZBEWERTUNG ihres Folgezustands, dafuer
    # braucht es ein Netz im Drafting-Pfad. Wie bei tau deshalb Warnung statt
    # SystemExit, wenn der Modus nicht passt.
    if not (0.0 <= deviate_prob <= 1.0):
        raise SystemExit(f"❌ --deviate-prob muss in [0,1] liegen (0 = AUS), ist {deviate_prob}.")
    if deviate_candidates < 2:
        raise SystemExit(
            f"❌ --deviate-candidates muss >= 2 sein (unter 2 gibt es nichts zu filtern), "
            f"ist {deviate_candidates}."
        )
    if deviate_prob and mode != "network":
        print(f"  ⚠️  --deviate-prob={deviate_prob} wirkt nur bei --mode network "
              f"(die Abweichung braucht die Netzbewertung) -- bei --mode {mode!r} ist es ein No-Op.")
    # Aktionsabhaengige Temperatur (PREREG_v25_window.md par.14, Arme S2/S5):
    # MODUS, kein Skalierungsfaktor -- registriert sind GENAU ZWEI Regime:
    # 1 = die Staffel des Heuristik-Pfads (par.14), 2 = die glatte Form von
    # 0,2 bis 0,8 ueber die Aktionszahl (par.14d). Wirkt nur im netzgefuehrten
    # Self-Play (net_drafting_policy); --mode mcts hat die Staffel ohnehin
    # fest an, liest MOSAIC_ACTION_TEMP aber nicht -- deshalb wie bei tau
    # Warnung statt SystemExit.
    if action_temp not in (0, 1, 2):
        raise SystemExit(
            f"❌ --action-temp ist 0 (aus), 1 (Staffel) oder 2 (glatt), ist {action_temp}.")
    if action_temp and mode != "network":
        print(f"  ⚠️  --action-temp={action_temp} wirkt nur bei --mode network "
              f"(net_drafting_policy) -- bei --mode {mode!r} ist es ein No-Op.")
    # Weg B (PREREG_start_position_seeding.md par.9f): Ausflug -- an EINER per
    # gewichtetem Reservoir gezogenen Stelle wird der Zustand geklont, die
    # Hauptpartie laeuft unbeirrt weiter, vom Klon laeuft NACH der Hauptpartie
    # eine eigene Partie bis zum Ende. Wirkt nur im netzgefuehrten Self-Play
    # (die Reservoir-Gewichtung und der Ausflug selbst brauchen das Netz) --
    # wie bei deviate/tau/action_temp deshalb Warnung statt SystemExit, wenn
    # der Modus nicht passt.
    if not (0.0 <= excursion_prob <= 1.0):
        raise SystemExit(f"❌ --excursion-prob muss in [0,1] liegen (0 = AUS), ist {excursion_prob}.")
    if excursion_prob and mode != "network":
        print(f"  ⚠️  --excursion-prob={excursion_prob} wirkt nur bei --mode network "
              f"(der Ausflug braucht die Reservoir-Gewichtung und die Netz-Suche) -- "
              f"bei --mode {mode!r} ist es ein No-Op.")
    # Startkuppel-Streuung (PREREG_start_dome_choice.md par.9b,
    # PREREG_v29_window.md par.6b): je Partie und je Spieler unabhaengig wird
    # der Slot der Startkuppel gleichverteilt gezogen statt von der Handregel
    # gelegt; Platte und Rotation bleiben Handregel. Zweck ist die Abdeckung
    # des Zustandsraums, den ein Gegner mit anderer Regel erzeugt -- NICHT,
    # einen besseren Slot zu lernen (Stufe 0: der Bestandsslot ist der beste).
    # Anders als deviate/excursion braucht das KEIN Netz, wirkt also in beiden
    # Modi -- deshalb hier keine Modus-Warnung.
    if not (0.0 <= start_slot_random_p <= 1.0):
        raise SystemExit(
            f"❌ --start-slot-random-p muss in [0,1] liegen (0 = AUS), ist {start_slot_random_p}.")
    if not (0.0 <= return_order_random_p <= 1.0):
        raise SystemExit(
            f"❌ --return-order-random-p muss in [0,1] liegen (0 = AUS), ist {return_order_random_p}.")
    # Spiegelknopf (PREREG_tie_mirror.md): Rust setzt ihn NUR in
    # run_net_self_play (knob_registry.rs, MOSAIC_TIE_MIRROR_P) -- Warnung statt
    # SystemExit bei falschem Modus, wie bei tau/deviate. Ausserhalb [0,1] hart
    # ab: Rust wuerde still auf 0.0 zurueckfallen (tie_mirror.rs tie_mirror_p).
    if tie_mirror_p is not None and not (0.0 <= tie_mirror_p <= 1.0):
        raise SystemExit(f"❌ --tie-mirror-p muss in [0,1] liegen (0 = AUS), ist {tie_mirror_p}.")
    if tie_mirror_p and mode != "network":
        print(f"  ⚠️  --tie-mirror-p={tie_mirror_p} wirkt nur bei --mode network "
              f"(run_net_self_play) -- bei --mode {mode!r} ist es ein No-Op.")
    if excursion_reshuffle and not excursion_prob:
        print("  ℹ️  --excursion-reshuffle ohne --excursion-prob: es entsteht kein Ausflug, "
              "der Knopf hat nichts zu mischen (Record-Bytes unveraendert).")
    if excursion_kl_weight and not excursion_prob:
        print("  ℹ️  --excursion-kl-weight ohne --excursion-prob: es entsteht kein Ausflug, "
              "der Knopf gewichtet keinen Abzweig (Record-Bytes unveraendert).")
    # Doppelquelle: die drei Knoepfe gab es vor ihren Flags nur als Variable.
    # Wer das Flag setzt UND eine abweichende Variable aus Kette/Shell erbt,
    # haette zwei Quellen; das Manifest (`mosaic_env`) zeigte die geerbte, der
    # Worker faehrt das Flag. Darum Abbruch statt stiller Ueberschreibung.
    # Ohne Flag bleibt alles wie bisher (die geerbte Variable wirkt).
    for _flag, _env, _want in (
            ("--tie-mirror-p", "MOSAIC_TIE_MIRROR_P",
             None if tie_mirror_p is None else str(tie_mirror_p)),
            ("--label-rng-split", "MOSAIC_LABEL_RNG_SPLIT", "1" if label_rng_split else None),
            ("--excursion-reshuffle", "MOSAIC_EXCURSION_RESHUFFLE",
             "1" if excursion_reshuffle else None),
            ("--excursion-kl-weight", "MOSAIC_EXCURSION_KL_WEIGHT",
             "1" if excursion_kl_weight else None)):
        _have = os.environ.get(_env)
        if _want is not None and _have is not None and _have != _want:
            raise SystemExit(f"❌ {_flag} will {_env}={_want!r}, die Umgebung traegt schon "
                             f"{_have!r} (Doppelquelle: Variable aus Kette/Shell entfernen).")
    # Klasse W (PREREG_asymmetric_selfplay.md par.2/par.3a): Wuerfel-Kuppelplatten
    # auf einer Seite je Partie. Harte Fehler statt Warnung: eine W-Klasse, die
    # still als G-G laeuft, waere ein falsch etikettierter Korpus.
    if dome_dice_sims < 1:
        raise SystemExit(f"❌ --dome-dice-sims muss >= 1 sein, ist {dome_dice_sims}.")
    # par.5d (Eroeffnungs-Wuerfel): Bereich wie Rust (self_play.rs
    # parse_dome_dice_last_round), 4 = alle Plattenrunden (Bestand).
    if not (1 <= dome_dice_last_round <= 4):
        raise SystemExit(f"❌ --dome-dice-last-round muss 1..4 sein, ist {dome_dice_last_round}.")
    if dome_dice_last_round != 4 and not dome_dice:
        raise SystemExit(f"❌ --dome-dice-last-round={dome_dice_last_round} wirkt nur mit --dome-dice "
                         "(ohne Klasse W waere der Knopf still wirkungslos).")
    if dome_dice and mode != "network":
        raise SystemExit("❌ --dome-dice wirkt nur bei --mode network (die Platzsuche braucht das Netz).")
    # F8 (par.3a): Ausflug und Wuerfel nie zusammen -- ein Ausflug erbte die
    # Wuerfel-Seite nicht und liefe als G-G-Fortsetzung einer W-Partie weiter.
    # Rust lehnt dieselbe Kombination in run_net_self_play ab.
    if dome_dice and excursion_prob > 0:
        raise SystemExit(f"❌ --dome-dice und --excursion-prob={excursion_prob} schliessen sich aus "
                         "(F8, PREREG_asymmetric_selfplay.md par.3a): Ausfluege bleiben in der "
                         "G-G-Klasse value-excursion.")
    # Doppelquelle wie oben: der Worker setzt beide Variablen immer; eine
    # abweichende geerbte Variable wuerde still ueberschrieben.
    for _env, _want in (("MOSAIC_DOME_DICE", "1" if dome_dice else "0"),
                        ("MOSAIC_DOME_DICE_SIMS", str(dome_dice_sims)),
                        ("MOSAIC_DOME_DICE_LAST_ROUND", str(dome_dice_last_round))):
        _have = os.environ.get(_env)
        if _have is not None and _have != _want:
            raise SystemExit(f"❌ {_env}={_have!r} aus Kette/Shell widerspricht den Flags "
                             f"(--dome-dice/--dome-dice-sims -> {_want!r}); Variable entfernen.")
    # W, naechste Form (PREREG_asymmetric_selfplay.md par.5d3): Bereiche wie Rust
    # (self_play.rs dome_dice_place_eps [0, 1], dome_dice_prior_temp [0, 1000]); beide
    # wirken nur mit --dome-dice (sonst waeren sie still wirkungslos).
    if not (0.0 <= dome_dice_place_eps <= 1.0):
        raise SystemExit(f"❌ --dome-dice-place-eps muss in [0, 1] liegen, ist {dome_dice_place_eps}.")
    if not (0.0 <= dome_dice_prior_temp <= 1000.0):
        raise SystemExit(f"❌ --dome-dice-prior-temp muss in [0, 1000] liegen, ist {dome_dice_prior_temp}.")
    if (dome_dice_place_eps or dome_dice_prior_temp) and not dome_dice:
        raise SystemExit("❌ --dome-dice-place-eps/--dome-dice-prior-temp wirken nur mit --dome-dice.")
    for _env, _want in (("MOSAIC_DOME_DICE_PLACE_EPS", repr(float(dome_dice_place_eps))),
                        ("MOSAIC_DOME_DICE_PRIOR_TEMP", repr(float(dome_dice_prior_temp)))):
        _have = os.environ.get(_env)
        if _have is not None and _have != _want:
            raise SystemExit(f"❌ {_env}={_have!r} aus Kette/Shell widerspricht den Flags "
                             f"(--dome-dice-place-eps/--dome-dice-prior-temp -> {_want!r}); Variable entfernen.")
    # Zurueckgebaute Arme (Stoerer, Exploiter-Gegner): geerbte Variablen abfangen.
    _retired_env_error = retired_arm_env_error(os.environ)
    if _retired_env_error:
        raise SystemExit(f"❌ {_retired_env_error}")
    # Stichentscheid der tau-Zugwahl (PREREG_asymmetric_selfplay.md par.5e1 Frage 3).
    # Bereich und Ausschluesse wie Rust (net_mcts.rs sanitize_tau_tiebreak_q,
    # self_play.rs tiebreak_side_conflict); harte Fehler wie bei W und S.
    if tau_tiebreak_q not in (0, 1, 2):
        raise SystemExit(f"❌ --tau-tiebreak-q muss 0, 1 oder 2 sein, ist {tau_tiebreak_q}.")
    if tau_tiebreak_q and not tau_argmax_from_move:
        print(f"  ⚠️  --tau-tiebreak-q={tau_tiebreak_q} wirkt nur im tau-Zweig "
              "(--tau-argmax-from-move > 0); ohne ihn wird gesampelt, der Knopf ist ein No-Op.")
    if tau_tiebreak_side:
        if mode != "network":
            raise SystemExit("❌ --tau-tiebreak-side wirkt nur bei --mode network.")
        # Ein Spec-Feld `tau_tiebreak_q` geht dem Flag vor (net_mcts.rs from_spec_file).
        _spec_q = 0
        if spec:
            try:
                with open(spec, encoding="utf-8") as _f:
                    _spec_q = int(json.load(_f).get("tau_tiebreak_q", 0) or 0)
            except (OSError, ValueError, TypeError):
                _spec_q = 0
        if not (_spec_q or tau_tiebreak_q):
            raise SystemExit("❌ --tau-tiebreak-side verlangt --tau-tiebreak-q 1 oder 2 (oder das "
                             "Spec-Feld tau_tiebreak_q); mit 0 waeren beide Seiten gleich (par.5e1).")
        if dome_dice:
            raise SystemExit("❌ --tau-tiebreak-side schliesst --dome-dice aus "
                             "(par.5e1 misst G gegen G mit nur einem Unterschied).")
        if excursion_prob > 0:
            raise SystemExit(f"❌ --tau-tiebreak-side und --excursion-prob={excursion_prob} schliessen "
                             "sich aus (wie F8): ein Ausflug erbte die Seite nicht.")
    # Doppelquelle wie bei W und S: der Worker setzt beide Variablen immer.
    for _env, _want in (("MOSAIC_TAU_TIEBREAK_SIDE", "1" if tau_tiebreak_side else "0"),
                        ("MOSAIC_TAU_TIEBREAK_Q", str(int(tau_tiebreak_q)))):
        _have = os.environ.get(_env)
        if _have is not None and _have != _want:
            raise SystemExit(f"❌ {_env}={_have!r} aus Kette/Shell widerspricht den Flags "
                             f"(--tau-tiebreak-side/--tau-tiebreak-q -> {_want!r}); Variable entfernen.")
    # DAgger-Lehrer (PREREG_entity_search_generations.md par.6): Ausschluesse wie
    # Rust (self_play.rs teacher_conflict), harte Fehler VOR dem Lauf.
    if (label_spec or label_sims is not None) and not label_model:
        raise SystemExit("❌ --label-spec/--label-sims verlangen --label-model.")
    if label_sims is not None and label_sims < 1:
        raise SystemExit(f"❌ --label-sims muss >= 1 sein, ist {label_sims}.")
    if label_model:
        if mode != "network":
            raise SystemExit("❌ --label-model wirkt nur bei --mode network.")
        if dome_dice:
            raise SystemExit("❌ --label-model schliesst --dome-dice aus.")
        if excursion_prob > 0:
            raise SystemExit(f"❌ --label-model und --excursion-prob={excursion_prob} schliessen sich aus "
                             "(Ausflug mit Lehrer nicht gebaut).")
        if pcr_full_prob is not None:
            raise SystemExit("❌ --label-model und --pcr-full-prob schliessen sich aus.")
        label_model = _resolve_model_path(label_model, "Lehrer-Modell")
        if label_spec and not os.path.exists(label_spec):
            raise SystemExit(f"❌ --label-spec {label_spec!r} existiert nicht.")
    for _env, _want in (("MOSAIC_LABEL_MODEL", label_model or ""),
                        ("MOSAIC_LABEL_SPEC", label_spec or ""),
                        ("MOSAIC_LABEL_SIMS", "" if label_sims is None else str(int(label_sims)))):
        _have = os.environ.get(_env)
        if _have is not None and _have != _want:
            raise SystemExit(f"❌ {_env}={_have!r} aus Kette/Shell widerspricht den Flags "
                             f"(--label-model/--label-spec/--label-sims -> {_want!r}); Variable entfernen.")
    # Blatt-Stichprobe der Suche (PREREG_entity_value_metric_validation.md par.7f):
    # Bereich und Ausschluesse wie Rust (self_play.rs parse_leaf_sample_k,
    # leaf_sample_conflict). Das Ausspielen eines Blatts leitet keine Seite ab
    # (Gegner-Netz, Wuerfel, Stoerer, Stichentscheid) und ruft keinen Lehrer.
    if not (0 <= leaf_sample_k <= 1000):
        raise SystemExit(f"❌ --leaf-sample-k muss in 0..1000 liegen (0 = AUS), ist {leaf_sample_k}.")
    if leaf_sample_k:
        if mode != "network":
            raise SystemExit("❌ --leaf-sample-k wirkt nur bei --mode network (die Blaetter kommen aus der Netzsuche).")
        if dome_dice or tau_tiebreak_side or label_model:
            raise SystemExit("❌ --leaf-sample-k schliesst --dome-dice, "
                             "--tau-tiebreak-side und --label-model aus (par.7f): das Ausspielen erbte "
                             "die Seite bzw. den Lehrer nicht.")
    _have = os.environ.get("MOSAIC_LEAF_SAMPLE_K")
    if _have is not None and _have != str(int(leaf_sample_k)):
        raise SystemExit(f"❌ MOSAIC_LEAF_SAMPLE_K={_have!r} aus Kette/Shell widerspricht dem Flag "
                         f"(--leaf-sample-k -> {int(leaf_sample_k)!r}); Variable entfernen.")
    if mode not in ("mcts", "network"):
        raise SystemExit(f"❌ Unbekannter Modus: {mode}. Verwende 'mcts' oder 'network'.")
    if mode == "network" and not model:
        raise SystemExit(
            "❌ --mode network benötigt --model (z.B. alphazero_s100.onnx). "
            "Vorher 'export_onnx.py <version>' bzw. train.py ausführen."
        )
    if model:
        # --model gegen den models/-Ordner auflösen: der bloße Dateiname genügt
        # (z.B. "alphazero_s100.onnx"). Ein existierender expliziter Pfad bleibt.
        # Gilt jetzt auch für --mode mcts (siehe unten, Netz-Rundenübergangs-
        # Labels) -- nicht mehr nur für --mode network.
        model = _resolve_model_path(model, "Modell")
    return model, replace(knobs, label_model=label_model)


def export_worker_env(knobs: SelfPlayKnobs) -> None:
    """Setzt die `MOSAIC_*`-Variablen dieses Worker-Prozesses aus den Knoepfen.
    Muss VOR `import mosaic_rust` laufen (Rust liest per OnceLock). Welche
    Variablen immer und welche nur bei gegebenem Flag gesetzt werden, steht je
    Knopf in `SelfPlayKnobs`."""
    tau_argmax_from_move = knobs.tau_argmax_from_move
    deviate_prob = knobs.deviate_prob
    deviate_candidates = knobs.deviate_candidates
    action_temp = knobs.action_temp
    excursion_prob = knobs.excursion_prob
    start_slot_random_p = knobs.start_slot_random_p
    return_order_random_p = knobs.return_order_random_p
    excursion_profile = knobs.excursion_profile
    tie_mirror_p = knobs.tie_mirror_p
    label_rng_split = knobs.label_rng_split
    excursion_reshuffle = knobs.excursion_reshuffle
    excursion_kl_weight = knobs.excursion_kl_weight
    dome_dice = knobs.dome_dice
    dome_dice_sims = knobs.dome_dice_sims
    dome_dice_last_round = knobs.dome_dice_last_round
    dome_dice_place_eps = knobs.dome_dice_place_eps
    dome_dice_prior_temp = knobs.dome_dice_prior_temp
    tau_tiebreak_side = knobs.tau_tiebreak_side
    tau_tiebreak_q = knobs.tau_tiebreak_q
    label_model = knobs.label_model
    label_spec = knobs.label_spec
    label_sims = knobs.label_sims
    leaf_sample_k = knobs.leaf_sample_k
    os.environ["MOSAIC_TAU_ARGMAX_FROM_MOVE"] = str(tau_argmax_from_move)
    os.environ["MOSAIC_DEVIATE_PROB"] = str(deviate_prob)
    os.environ["MOSAIC_DEVIATE_CANDIDATES"] = str(deviate_candidates)
    os.environ["MOSAIC_ACTION_TEMP"] = str(action_temp)
    os.environ["MOSAIC_EXCURSION_PROB"] = str(excursion_prob)
    os.environ["MOSAIC_START_SLOT_RANDOM_P"] = str(start_slot_random_p)
    # PREREG_dome_return_order.md par.11a: dieselbe Stelle und derselbe Grund wie
    # oben -- Rust liest MOSAIC_RETURN_ORDER_RANDOM_P per OnceLock, also muss die
    # Variable VOR `import mosaic_rust` stehen.
    os.environ["MOSAIC_RETURN_ORDER_RANDOM_P"] = str(return_order_random_p)
    if excursion_profile:
        os.environ["MOSAIC_EXCURSION_PROFILE"] = excursion_profile
    # Fahrplan 3e: nur bei gegebenem Flag, siehe Docstring.
    if tie_mirror_p is not None:
        os.environ["MOSAIC_TIE_MIRROR_P"] = str(tie_mirror_p)
    if label_rng_split:
        os.environ["MOSAIC_LABEL_RNG_SPLIT"] = "1"
    if excursion_reshuffle:
        os.environ["MOSAIC_EXCURSION_RESHUFFLE"] = "1"
    if excursion_kl_weight:
        os.environ["MOSAIC_EXCURSION_KL_WEIGHT"] = "1"
    # Klasse W: immer gesetzt (siehe Docstring), Rust liest per OnceLock.
    os.environ["MOSAIC_DOME_DICE"] = "1" if dome_dice else "0"
    os.environ["MOSAIC_DOME_DICE_SIMS"] = str(dome_dice_sims)
    # par.5d: ebenso immer gesetzt; Rust liest sie nur bei MOSAIC_DOME_DICE=1.
    os.environ["MOSAIC_DOME_DICE_LAST_ROUND"] = str(dome_dice_last_round)
    # par.5d3: eps-Fenster der Platzwahl und Temperatur der Quellenregel, immer
    # gesetzt (0 = Bestand); Rust liest beide per OnceLock.
    os.environ["MOSAIC_DOME_DICE_PLACE_EPS"] = repr(float(dome_dice_place_eps))
    os.environ["MOSAIC_DOME_DICE_PRIOR_TEMP"] = repr(float(dome_dice_prior_temp))
    # par.5e1: wie Klasse W/S immer gesetzt (0 = Bestand).
    os.environ["MOSAIC_TAU_TIEBREAK_SIDE"] = "1" if tau_tiebreak_side else "0"
    os.environ["MOSAIC_TAU_TIEBREAK_Q"] = str(int(tau_tiebreak_q))
    # DAgger-Lehrer: immer gesetzt (leer = aus / Default).
    os.environ["MOSAIC_LABEL_MODEL"] = label_model or ""
    os.environ["MOSAIC_LABEL_SPEC"] = label_spec or ""
    os.environ["MOSAIC_LABEL_SIMS"] = "" if label_sims is None else str(int(label_sims))
    # par.7f: immer gesetzt (0 = aus).
    os.environ["MOSAIC_LEAF_SAMPLE_K"] = str(int(leaf_sample_k))


def start_banner(mode: str, model: str | None, num_games: int, simulations: int, c_puct: float,
                 add_root_noise: bool, deterministic: bool, record_rtv: bool, threads: int,
                 chunk: int, per_file: int, timeout_secs: int, knobs: SelfPlayKnobs) -> str:
    """Die Startzeile des Laufs (die frueher `generate_data` selbst zusammensetzte)."""
    tau_argmax_from_move = knobs.tau_argmax_from_move
    deviate_prob = knobs.deviate_prob
    deviate_candidates = knobs.deviate_candidates
    action_temp = knobs.action_temp
    excursion_prob = knobs.excursion_prob
    start_slot_random_p = knobs.start_slot_random_p
    dome_dice = knobs.dome_dice
    dome_dice_sims = knobs.dome_dice_sims
    dome_dice_last_round = knobs.dome_dice_last_round
    tau_tiebreak_side = knobs.tau_tiebreak_side
    tau_tiebreak_q = knobs.tau_tiebreak_q
    label_model = knobs.label_model
    label_spec = knobs.label_spec
    label_sims = knobs.label_sims
    leaf_sample_k = knobs.leaf_sample_k
    rtv_status = "an (--rtv)" if record_rtv else "AUS (Standard, Task #85)"
    _label_status = (f"{label_model} @{label_sims or simulations}, Spec {label_spec or 'Env-Default'}"
                     if label_model else "AUS (Standard)")
    # τ-Annealing (PREREG Messung 3): nur informativ, solange --deterministic
    # nicht gesetzt ist -- dieses Flag argmaxt ohnehin die GANZE Partie, der
    # Zug-Schwellenwert waere dann wirkungslos (net_drafting_policy prüft
    # `deterministic` zuerst).
    if deterministic:
        tau_status = "irrelevant (--deterministic argmaxt bereits die ganze Partie)"
    elif tau_argmax_from_move:
        tau_status = f"ab Zug {tau_argmax_from_move} ARGMAX (Messung 3)"
    else:
        tau_status = "AUS (Standard, τ=1/Sampling durchgehend)"
    # Weg C (par.9c): eine Zeile, damit im Log ablesbar ist, ob abgewichen wird.
    if deviate_prob:
        deviate_status = (f"p={deviate_prob} @ gemessene Verteilung (Runde x Index), "
                          f"{deviate_candidates} Kandidaten (par.9c/par.9h)")
    else:
        deviate_status = "AUS (Standard)"
    # par.14: die Temperatur wirkt nur im Sampling-Zweig -- argmax (ob per
    # --deterministic oder ab dem tau-Umschaltpunkt) haengt nicht von einer
    # monotonen Transformation der Gewichte ab.
    if not action_temp:
        action_temp_status = "AUS (Standard, τ=1 auf rohen Besuchen)"
    elif deterministic:
        action_temp_status = "irrelevant (--deterministic argmaxt bereits die ganze Partie)"
    else:
        form = ("Staffel T(n)=0,7/0,4/0,15 (par.14)" if action_temp == 1
                else "glatt T(n)=0,2..0,8 log ueber |Aktionen|, Anker 2 und 72 (par.14d/14g)")
        if tau_argmax_from_move:
            action_temp_status = (f"an: {form}, ab Zug {tau_argmax_from_move} "
                                  f"wirkungslos (argmax hat Vorrang)")
        else:
            action_temp_status = f"an: {form}"
    # Weg B (par.9f): eine Zeile, damit im Log ablesbar ist, ob ein Ausflug
    # entstehen kann (nur die Wahrscheinlichkeit -- OB tatsaechlich einer
    # entsteht, entscheidet das Bernoulli-Gate je Partie in Rust).
    if excursion_prob:
        excursion_status = (f"p={excursion_prob}, EINE erzwungene Abweichung am ersten "
                            f"Halbzug, danach argmax (par.9f)")
    else:
        excursion_status = "AUS (Standard)"
    # par.9b: eine Zeile, damit im Log ablesbar ist, ob gestreut wird (OB eine
    # einzelne Setzung gestreut wird, entscheidet das Bernoulli-Gate je Partie
    # und je Spieler in Rust).
    if start_slot_random_p:
        start_slot_status = (f"p={start_slot_random_p} je Spieler, Slot gleichverteilt, "
                             f"Record ohne Policy-Ziel (par.9b)")
    else:
        start_slot_status = "AUS (Standard)"
    dome_dice_status = (f"AN: eine Seite je Partie wuerfelt Platte/Tiefe/Rotation, Platzsuche "
                        f"{dome_dice_sims} Sims deterministisch, bis Runde {dome_dice_last_round} "
                        f"(Klasse W)" if dome_dice
                        else "AUS (Standard)")
    if mode == "network":
        return (f"🚀 Starte Netz-Self-Play (Rust): {num_games} Spiele | Modell {model} | "
              f"base_sims {simulations} | c_puct {c_puct} | "
              f"Root-Noise {'an' if add_root_noise else 'AUS'} | "
              f"Zugwahl {'ARGMAX (deterministisch)' if deterministic else 'Sampling (Standard)'} | "
              f"τ-Annealing {tau_status} | "
              f"Aktions-Temperatur {action_temp_status} | "
              f"Abweichung {deviate_status} | "
              f"Ausflug {excursion_status} | "
              f"Startslot-Streuung {start_slot_status} | "
              f"Wuerfel-Kuppelplatten {dome_dice_status} | "
              f"tau-Stichentscheid Modus {tau_tiebreak_q}"
              f"{' nur auf einer Seite je Partie' if tau_tiebreak_side else ''} | "
              f"DAgger-Lehrer {_label_status} | "
              f"Blatt-Stichprobe {('k=' + str(leaf_sample_k) + ' je Partie -> data/leafsample/leafsample_*.pkl') if leaf_sample_k else 'AUS (Standard)'} | "
              f"rtv-Labels {rtv_status} | "
              f"Threads {threads or 'alle Kerne'} | Chunk {chunk} | {per_file} Spiele/Datei | "
              f"Chunk-Hänger-Timeout {timeout_secs}s")
    elif mode == "mcts" and model:
        # Heuristik entscheidet WEITERHIN ausschließlich über Züge -- optional
        # (Standard AUS, siehe --rtv) werden die vier Rundenübergänge
        # zusätzlich per Netz-Chance-Node-Sampling gelabelt
        # (round_transition_value, siehe round_transition_deep.rs). Kein
        # Vertrauen in die Netz-Suchqualität nötig, nur in dessen
        # Blattbewertung an den Übergängen. ~20s/Partie zusätzlich, wenn an
        # (Stand dieser Kalibrierung, siehe round_transition_deep.rs-Kommentar).
        return (f"🚀 Starte MCTS Self-Play (Rust) mit Netz-Rundenübergangs-Labels {rtv_status}: "
              f"{num_games} Spiele | "
              f"Modell {model} | Sims {simulations} | Threads {threads or 'alle Kerne'} | "
              f"Startslot-Streuung {start_slot_status} | "
              f"Chunk {chunk} | {per_file} Spiele/Datei | "
              f"Chunk-Hänger-Timeout {timeout_secs}s")
    else:
        return (f"🚀 Starte MCTS Self-Play (Rust): {num_games} Spiele "
              f"(Sims: {simulations} | Threads: {threads or 'alle Kerne'} | "
              f"Startslot-Streuung {start_slot_status} | "
              f"Chunk: {chunk} | {per_file} Spiele/Datei | Chunk-Hänger-Timeout {timeout_secs}s)")


def resolve_cli_knobs(args) -> tuple[float | None, int]:
    """Pruefungen nach dem Parsen der Kommandozeile (frueher im `__main__`-Block):
    `--spec`, `--value-only`, `--seed-positions`. Gibt `(pcr_full_prob,
    pcr_cheap_sims)` zurueck, bei `--value-only` mit 0.0 und `--sims`."""
    if args.spec and args.mode != "network":
        raise SystemExit("❌ --spec: nur --mode network (die anderen Einstiege nehmen kein Spec).")
    if args.spec and not os.path.exists(args.spec):
        raise SystemExit(f"❌ --spec fehlt: {args.spec}")

    # --value-only (v20-Zwei-Klassen-Schwarm): expliziter Modus statt
    # Epsilon-Hack -- pcr_full_prob=0.0 heisst "kein Zug voll", das
    # --sims-Budget wird zum Cheap-Budget jedes Zugs.
    _resolved_pcr_full_prob = args.pcr_full_prob
    _resolved_pcr_cheap_sims = args.pcr_cheap_sims
    if args.value_only:
        if args.pcr_full_prob is not None:
            raise SystemExit("❌ --value-only und --pcr-full-prob schliessen sich aus.")
        if args.mode != "network":
            raise SystemExit("❌ --value-only ist nur mit --mode network sinnvoll.")
        _resolved_pcr_full_prob = 0.0
        _resolved_pcr_cheap_sims = args.sims

    if args.seed_positions and args.mode != "network":
        raise SystemExit("❌ --seed-positions: nur --mode network.")
    if args.seed_positions and not os.path.exists(args.seed_positions):
        raise SystemExit(f"❌ --seed-positions fehlt: {args.seed_positions}")
    return _resolved_pcr_full_prob, _resolved_pcr_cheap_sims
