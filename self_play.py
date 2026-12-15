"""
Self-Play Datengenerierung für Mosaic-AI — Rust-Hybrid.

Die gesamte Spiel-/Suchschleife läuft jetzt in Rust (`mosaic_rust.self_play_games`,
rayon-parallel, GIL frei). Dieses Skript ist nur noch der schlanke Treiber: es
ruft Rust auf, gruppiert die zurückgelieferten Step-Records nach Spiel und
pickled sie im UNVERÄNDERTEN Format (das `train.py` / `MosaicDataset` liest).

Modi:
  --mode mcts             Heuristik-MCTS in Rust (kein Netz)
  --mode mcts --model X   Heuristik-MCTS, ZUSÄTZLICH mit round_transition_value-
                          Labels aus Modell X (Netz-Chance-Node-Sampling an den
                          vier Rundenübergängen, siehe round_transition_deep.rs)
                          -- Zugentscheidungen bleiben komplett heuristisch
  --mode network          AlphaZero-Netz in Rust (Phase B: benötigt ONNX-Export)

Verwendung:
  python self_play.py --mode mcts --games 1500 --sims 50 --version v0 --threads 8
  python self_play.py --mode mcts --model alphazero_v8c.onnx --games 500 --sims 50 --version v0
"""
import os
import sys
import json
import time
import pickle
import argparse
from datetime import datetime

# Windows-Konsolen (cp1252) können die Emoji-Ausgaben sonst nicht kodieren.
try:
    sys.stdout.reconfigure(encoding="utf-8")
except Exception:
    pass

# Rezeptdatei (docs/working_rules.md, Arbeitskonventionen, "Rezeptdatei statt
# langer Flag-Listen"). Das `env` des Rezepts muss stehen, BEVOR `config`
# importiert wird (liest MOSAIC_DATA_DIR beim Import, config.py:28) und bevor
# `mosaic_rust` einen OnceLock-Getter liest. Darum hier, vor allen
# Projekt-Importen; `tools/recipe_config.py` braucht nur die Standardbibliothek.
#
# Nur im HAUPTprozess (`__name__ == "__main__"`): die Chunk-Kinder
# (`mp.Process`, unter Windows spawn) importieren dieses Modul als
# `__mp_main__` neu und erben die Umgebung des Elternprozesses beim Start --
# ein zweites Anwenden faende die Variablen schon gesetzt vor.
from tools.recipe_config import (RecipeError, apply_recipe_env_from_argv,  # noqa: E402
                                 apply_to_parser, check_engine_config,
                                 expected_engine_config, manifest_block)

# Variablen, die dieses Werkzeug SELBST aus einem Flag setzt (Worker,
# `selfplay_knobs.export_worker_env`). Stuende eine davon im `env` eines Rezepts, gaebe es zwei
# Quellen fuer denselben Knopf, und der Worker ueberschriebe die des Rezepts
# still. Das Rezept setzt darum das FLAG (Schluessel = argparse-dest, hier der
# Wert), nie die Variable; `apply_env` bricht mit diesem Hinweis ab.
RECIPE_RESERVED_ENV = {
    "MOSAIC_TAU_ARGMAX_FROM_MOVE": "tau_argmax_from_move",
    "MOSAIC_DEVIATE_PROB": "deviate_prob",
    "MOSAIC_DEVIATE_CANDIDATES": "deviate_candidates",
    "MOSAIC_ACTION_TEMP": "action_temp",
    "MOSAIC_EXCURSION_PROB": "excursion_prob",
    "MOSAIC_EXCURSION_PROFILE": "excursion_profile",
    "MOSAIC_START_SLOT_RANDOM_P": "start_slot_random_p",
    "MOSAIC_RETURN_ORDER_RANDOM_P": "return_order_random_p",
    "MOSAIC_TIE_MIRROR_P": "tie_mirror_p",
    "MOSAIC_LABEL_RNG_SPLIT": "label_rng_split",
    "MOSAIC_EXCURSION_RESHUFFLE": "excursion_reshuffle",
    "MOSAIC_EXCURSION_KL_WEIGHT": "excursion_kl_weight",
    # Klasse W (PREREG_asymmetric_selfplay.md par.2/par.3a).
    "MOSAIC_DOME_DICE": "dome_dice",
    "MOSAIC_DOME_DICE_SIMS": "dome_dice_sims",
    # Eroeffnungs-Wuerfel (PREREG_asymmetric_selfplay.md par.5d).
    "MOSAIC_DOME_DICE_LAST_ROUND": "dome_dice_last_round",
    # W, naechste Form (PREREG_asymmetric_selfplay.md par.5d3).
    "MOSAIC_DOME_DICE_PLACE_EPS": "dome_dice_place_eps",
    "MOSAIC_DOME_DICE_PRIOR_TEMP": "dome_dice_prior_temp",
    # Stichentscheid der tau-Zugwahl, Seitenknopf (PREREG_asymmetric_selfplay.md par.5e1).
    "MOSAIC_TAU_TIEBREAK_SIDE": "tau_tiebreak_side",
    "MOSAIC_TAU_TIEBREAK_Q": "tau_tiebreak_q",
    # DAgger-Lehrer (PREREG_entity_search_generations.md par.6).
    "MOSAIC_LABEL_MODEL": "label_model",
    "MOSAIC_LABEL_SPEC": "label_spec",
    "MOSAIC_LABEL_SIMS": "label_sims",
    # Blatt-Stichprobe der Suche (PREREG_entity_value_metric_validation.md par.7f).
    "MOSAIC_LEAF_SAMPLE_K": "leaf_sample_k",
}

_RECIPE_PRE = None
if __name__ == "__main__":
    try:
        _RECIPE_PRE = apply_recipe_env_from_argv(
            tool="self_play",
            reserved={name: f"setzt self_play.py aus dem Flag; im Rezept den Schluessel "
                            f"{dest!r} verwenden" for name, dest in RECIPE_RESERVED_ENV.items()})
    except RecipeError as _e:
        raise SystemExit(f"❌ Rezept abgelehnt: {_e}")

from config import DATA_DIR, MODELS_DIR, BASE_DIR
from selfplay_manifest import _write_run_manifest, _append_laufzeit
from corpus_io import dump_records, load_records
from selfplay_knobs import (SelfPlayKnobs, _resolve_model_path,  # noqa: F401 (Re-Export)
                            resolve_cli_knobs, resolve_knobs, start_banner)

# GPU-Inferenzpfad (PREREG_gpu_inference_path.md §19, Nutzer-Auftrag 2026-08-13):
# das mit `--features ort_cuda_probe` gebaute Wheel bringt den ORT-CUDA-
# Kanal mit, der zur Laufzeit CUDA-12-DLLs braucht (cudart64_12, cublas64_12,
# cudnn64_9 u.a. -- siehe net_ort.rs-Modulkommentar). `torch` bringt genau
# diese DLLs in `torch/lib` schon mit (PREREG §11, dieselbe Datei-Liste),
# darum hier best-effort VOR dem `mosaic_rust`-Import bekanntmachen. Wirkt
# nur unter Windows (`add_dll_directory` existiert dort); No-Op, wenn `torch`
# fehlt oder die API nicht existiert (z.B. Linux) -- ein fehlender Zusatzpfad
# darf den Import nicht verhindern, `mosaic_rust` faellt in diesem Fall auf
# tract (CPU) zurueck, wie ohne diesen Knopf auch.
try:
    import torch as _torch_for_dll_path
    os.add_dll_directory(os.path.join(os.path.dirname(_torch_for_dll_path.__file__), "lib"))
except Exception:
    pass

try:
    import mosaic_rust as _mr
except ImportError as e:  # pragma: no cover
    raise SystemExit(
        "❌ Rust-Modul 'mosaic_rust' nicht gefunden. Bitte zuerst bauen:\n"
        "   cd engine && maturin build --release  (dann das Wheel installieren)\n"
        f"(Import-Fehler: {e})"
    )


from selfplay_worker import (  # noqa: F401 (Re-Export; Heimat ist selfplay_worker.py)
    ENGINE_CONFIG_PROBE_TIMEOUT_SECS, GAME_HANG_SAFETY_FACTOR, HEARTBEAT_POLL_INTERVAL_SECS,
    HEARTBEAT_TIMEOUT_SECS, MAX_CHUNK_TIMEOUT_SECS, MAX_CONSECUTIVE_CHUNK_FAILURES,
    MIN_CHUNK_TIMEOUT_SECS, _allow_system_sleep, _chunk_timeout_secs, _cleanup_progress_files,
    _internal_game_timeout_secs, _keep_system_awake, _probe_worker_engine_config,
    _recover_partial_progress, _run_chunk_supervised, _worker_run_chunk)


def _group_by_game(steps: list[dict]) -> list[list[dict]]:
    """Gruppiert die flache Step-Liste nach `game_id` (Reihenfolge bleibt erhalten)."""
    games: list[list[dict]] = []
    current_id = object()  # Sentinel
    for step in steps:
        gid = step.get("game_id")
        if gid != current_id:
            current_id = gid
            games.append([])
        games[-1].append(step)
    return games


def _check_completion(steps: list[dict], filename) -> None:
    """Prüft je Datei, wie viele Partien wirklich Phase::End erreicht haben
    (Rust-Feld 'completed', siehe self_play.rs). Abgebrochene Partien (Hänger-
    Schutz-Timeout) haben KEIN echtes Endergebnis in scores/winner — wurde als
    echter Bug beobachtet (30s-Timeout bei netzgeführter Suche zu knapp, siehe
    archive/STAGE2_TODO_ARCHIVED.md), deshalb hier ein Sanity-Check bei jeder
    generierten Datei."""
    games = _group_by_game(steps)
    if not games:
        return
    n = len(games)
    n_complete = sum(1 for g in games if g and g[-1].get("completed", True))
    if n_complete < n:
        print(f"  ⚠️  {filename.name}: nur {n_complete}/{n} Partien komplett "
              f"(Rest durch Hänger-Schutz abgebrochen — scores/winner unzuverlässig!)")


def _flush(steps: list[dict], version_name: str, tag: str, game_count: int) -> None:
    """Schreibt die akkumulierten Steps in eine .pkl (Dateinamens-Schema wie bisher)."""
    timestamp = datetime.now().strftime("%Y%m%d_%H%M")
    file_tag = f"_{tag}" if tag else ""
    filename = DATA_DIR / f"selfplay_{version_name}{file_tag}_{timestamp}_g{game_count}.pkl"
    # Komprimiert geschrieben, Endung bleibt .pkl (corpus_io-Doku: der Name
    # haengt an Cache-Schluessel, MOSAIC_DATA_EXCLUDE und allen Globs).
    # Gemessen 2026-08-26: Faktor 35,4 ueber 12 Dateien, 0,06 s Packen.
    dump_records(filename, steps)
    _check_completion(steps, filename)
    print(f"💾 {len(steps)} Züge gespeichert in '{filename}'")


def _flush_leaf_samples(records: list[dict], version_name: str, tag: str, game_count: int) -> None:
    """Blatt-Stichprobe der Suche (PREREG_entity_value_metric_validation.md
    par.7f): schreibt die Blatt-Records EINES Chunks nach
    `data/leafsample/leafsample_*.pkl`. Eigener UNTERORDNER, nicht nur ein
    eigenes Praefix: train.py und corpus_dataset.py sammeln jedes
    `data/*.pkl` ohne Praefixfilter ein (train.py `all_files`), ein
    Blatt-Record waere dort ein Spielschritt ohne Zug. Ein Record je Blatt.
    Geht ein Chunk ueber die Fortschrittsdatei-Rettung, sind seine Blaetter
    verloren (die Datei traegt nur Partien)."""
    timestamp = datetime.now().strftime("%Y%m%d_%H%M")
    file_tag = f"_{tag}" if tag else ""
    leaf_dir = DATA_DIR / "leafsample"
    leaf_dir.mkdir(parents=True, exist_ok=True)
    filename = leaf_dir / f"leafsample_{version_name}{file_tag}_{timestamp}_g{game_count}.pkl"
    dump_records(filename, records)
    n_done = sum(1 for r in records if r.get("completed"))
    print(f"🍃 {len(records)} Blatt-Records ({n_done} ausgespielt) gespeichert in '{filename}'")




def generate_data(mode: str, num_games: int, simulations: int, version_name: str,
                  tag: str = None, threads: int = 0, chunk: int = 10, seed: int = None,
                  per_file: int = 10, model: str = None, c_puct: float = 1.5,
                  add_root_noise: bool = True, deterministic: bool = False,
                  record_rtv: bool = False,
                  pcr_full_prob: float | None = None, pcr_cheap_sims: int = 150,
                  tau_argmax_from_move: int = 0, seed_positions: str = None,
                  heuristik_variante: str = "hv1",  # konvention-ok: Feldname der pyo3-Signatur des eingefrorenen Wheels
                  spec: str | None = None,
                  deviate_prob: float = 0.0,
                  deviate_candidates: int = 6, action_temp: int = 0,
                  excursion_prob: float = 0.0,
                  excursion_profile: str | None = None,
                  start_slot_random_p: float = 0.0,
                  return_order_random_p: float = 0.0,
                  tie_mirror_p: float | None = None,
                  label_rng_split: bool = False,
                  excursion_reshuffle: bool = False,
                  excursion_kl_weight: bool = False,
                  dome_dice: bool = False,
                  dome_dice_sims: int = 600,
                  dome_dice_last_round: int = 4,
                  tau_tiebreak_side: bool = False,
                  tau_tiebreak_q: int = 0,
                  dome_dice_place_eps: float = 0.0,
                  dome_dice_prior_temp: float = 0.0,
                  label_model: str | None = None,
                  label_spec: str | None = None,
                  label_sims: int | None = None,
                  leaf_sample_k: int = 0,
                  recipe_info: dict | None = None):
    # `recipe_info` (Rezeptdatei, docs/working_rules.md): None ohne Rezept,
    # sonst {"recipe": Recipe, "class": str|None, "overrides": dict} aus
    # `apply_to_parser`. Wirkt nur auf Manifest und Waechter, nie auf Partien.
    knobs = SelfPlayKnobs(
        pcr_full_prob=pcr_full_prob, pcr_cheap_sims=pcr_cheap_sims,
        tau_argmax_from_move=tau_argmax_from_move, seed_positions=seed_positions,
        heuristik_variante=heuristik_variante, spec=spec,  # konvention-ok: Feldname der pyo3-Signatur
        deviate_prob=deviate_prob, deviate_candidates=deviate_candidates,
        action_temp=action_temp, excursion_prob=excursion_prob,
        excursion_profile=excursion_profile, start_slot_random_p=start_slot_random_p,
        return_order_random_p=return_order_random_p, tie_mirror_p=tie_mirror_p,
        label_rng_split=label_rng_split, excursion_reshuffle=excursion_reshuffle,
        excursion_kl_weight=excursion_kl_weight, dome_dice=dome_dice,
        dome_dice_sims=dome_dice_sims, dome_dice_last_round=dome_dice_last_round,
        tau_tiebreak_side=tau_tiebreak_side, tau_tiebreak_q=tau_tiebreak_q,
        dome_dice_place_eps=dome_dice_place_eps, dome_dice_prior_temp=dome_dice_prior_temp,
        label_model=label_model, label_spec=label_spec, label_sims=label_sims,
        leaf_sample_k=leaf_sample_k)
    # Alle Vorab-Pruefungen (Reihenfolge und Meldungen unveraendert) und die
    # Aufloesung der Modellpfade: selfplay_knobs.resolve_knobs.
    model, knobs = resolve_knobs(mode, model, knobs)

    import random as _random
    DATA_DIR.mkdir(parents=True, exist_ok=True)
    run_timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
    prefix = f"{version_name}{('_' + tag) if tag else ''}_{run_timestamp}"
    base_seed = seed if seed is not None else _random.randint(0, 2**31 - 1)
    chunk = max(1, chunk)
    per_file = max(1, per_file)

    # Rezept: Manifest-Block und Waechter (docs/working_rules.md). Ohne Rezept
    # ist `_recipe_block` None und hier passiert nichts.
    _recipe_block = None
    if recipe_info is not None:
        _recipe = recipe_info["recipe"]
        _recipe_block = manifest_block(_recipe, _recipe.path, recipe_info.get("class"),
                                       recipe_info.get("overrides"))
        _expected = expected_engine_config(_recipe, recipe_info.get("class"))
    # Die engine_config des MANIFESTS kommt IMMER aus einem Chunk-Prozess (2026-09-27): der
    # Elternprozess sieht die Knoepfe nicht, die erst der Worker aus Flags setzt
    # (tie_mirror_p, label_rng_split, ...), und haette sonst z.B. tie_mirror_p 0,0 gemeldet,
    # waehrend die Partien mit 0,5 liefen (Probelauf 2026-09-27).
    _worker_cfg = None
    if mode == "network":
        _worker_cfg = _probe_worker_engine_config(mode, model, knobs)
    if recipe_info is not None:
        if _expected:
            # VOR dem ersten Spiel und vor dem Manifest: ein abweichender Lauf
            # soll keine Spur in data/ hinterlassen.
            _deviations = check_engine_config(_worker_cfg or {}, _expected)
            if _deviations:
                raise SystemExit("❌ Rezept-Waechter: engine_config des Chunk-Prozesses weicht vom "
                                 "Rezept (expect_engine_config) ab -- Abbruch vor dem ersten Spiel:\n  - "
                                 + "\n  - ".join(_deviations))
            print(f"🛡️  Rezept-Waechter gruen: {len(_expected)} Knoepfe wie erwartet "
                  f"({', '.join(sorted(_expected))}).")
            _recipe_block["engine_config_check"] = {
                "expected": _expected, "deviations": [],
                "source": "Chunk-Prozess (_probe_worker_engine_config)",
            }

    _write_run_manifest(version_name, run_timestamp, {
        "mode": mode, "games": num_games, "sims": simulations, "version": version_name,
        "tag": tag, "threads": threads, "chunk": chunk, "seed": base_seed,
        "per_file": per_file, "model": model, "c_puct": c_puct,
        "add_root_noise": add_root_noise, "deterministic": deterministic,
        "record_rtv": record_rtv, "tau_argmax_from_move": knobs.tau_argmax_from_move,
        "heuristik_variante": knobs.heuristik_variante,
        # Diese vier standen bis 2026-08-30 NICHT im Manifest, obwohl sie den
        # erzeugten Korpus veraendern -- genau die Falle "ein fehlendes Flag
        # meldet sich nicht, es ist ein Default" (Nutzer-Regel: vor jeder
        # Auswertung die cli_args des eigenen Laufs gegen die Referenz diffen;
        # das geht nur, wenn sie drinstehen). `spec` traegt den Such-Knopf
        # (implicit_minimax_alpha), das pcr-Paar unterscheidet Sockel von
        # Schwarm (--value-only setzt pcr_full_prob=0.0), `seed_positions`
        # die kuratierten Startstellungen.
        "spec": knobs.spec, "pcr_full_prob": knobs.pcr_full_prob,
        "pcr_cheap_sims": knobs.pcr_cheap_sims, "seed_positions": knobs.seed_positions,
        # Weg C (par.9c): Erzeugungs-Parameter, kein Spielparameter -- gehoert
        # deshalb ins Lauf-Manifest und NICHT in models/<name>.spec.json.
        # Ohne diese zwei Felder waere ein fehlendes Flag ein stiller Default
        # (Nutzer-Regel: cli_args des eigenen Laufs gegen die Referenz diffen).
        "deviate_prob": knobs.deviate_prob,
        "deviate_candidates": knobs.deviate_candidates,
        # par.14 (Arme S2/S5): Erzeugungs-Parameter wie das deviate-Paar --
        # ohne dieses Feld waere ein fehlendes Flag ein stiller Default, und
        # S1/S3/S4 waeren im Nachhinein nicht von S2/S5 zu unterscheiden.
        "action_temp": knobs.action_temp,
        # Weg B (par.9f): Erzeugungs-Parameter, kein Spielparameter -- gehoert
        # ins Lauf-Manifest, nicht in models/<name>.spec.json, aus demselben
        # Grund wie das deviate-Paar oben.
        "excursion_prob": knobs.excursion_prob,
        "excursion_profile": knobs.excursion_profile,
        # par.9b: Erzeugungs-Parameter wie die Paare oben -- gehoert ins
        # Lauf-Manifest, nicht in models/<name>.spec.json. Ohne dieses Feld
        # waere ein fehlendes Flag ein stiller Default, und ein v29-Korpus
        # waere im Nachhinein nicht von einem v28-Korpus zu unterscheiden.
        "start_slot_random_p": knobs.start_slot_random_p,
        # par.11a: derselbe Grund wie eine Zeile hoeher. Der Knopf streut die
        # Rueckgabe-Reihenfolge und veraendert damit den KORPUS; ohne dieses Feld
        # waere ein gestreuter Korpus im Nachhinein nicht von einem ungestreuten zu
        # unterscheiden.
        "return_order_random_p": knobs.return_order_random_p,
        # Fahrplan 3e: Erzeugungs-Knoepfe wie die Zeile darueber. `None`/False
        # heisst "Flag nicht gesetzt" -- dann gilt, was die Umgebung traegt
        # (steht im Manifest unter `mosaic_env`).
        "tie_mirror_p": knobs.tie_mirror_p,
        "label_rng_split": knobs.label_rng_split,
        "excursion_reshuffle": knobs.excursion_reshuffle,
        "excursion_kl_weight": knobs.excursion_kl_weight,
        # Klasse W (PREREG_asymmetric_selfplay.md par.2): Erzeugungs-Knoepfe wie die
        # Zeilen darueber; die engine_config des Chunk-Prozesses meldet dazu
        # `dome_dice`, `dome_dice_sims`, `dome_dice_source_rule` und (par.3b) die
        # Baum-Regel `dome_dice_tree_rule`.
        "dome_dice": knobs.dome_dice,
        "dome_dice_sims": knobs.dome_dice_sims,
        # par.5d: letzte Wuerfelrunde (engine_config meldet `dome_dice_last_round`,
        # null ohne Klasse W).
        "dome_dice_last_round": knobs.dome_dice_last_round,
        # par.5e1 Frage 3: die engine_config des Chunk-Prozesses meldet dazu
        # `tau_tiebreak_side` und `tau_tiebreak_q` (Env-Wert; ein Spec-Feld geht vor).
        "tau_tiebreak_side": knobs.tau_tiebreak_side,
        "tau_tiebreak_q": knobs.tau_tiebreak_q,
        # par.5d3: W, naechste Form; engine_config meldet `dome_dice_place_eps`,
        # `dome_dice_prior_temp` und die gueltige `dome_dice_source_rule`.
        "dome_dice_place_eps": knobs.dome_dice_place_eps,
        "dome_dice_prior_temp": knobs.dome_dice_prior_temp,
        # DAgger-Lehrer (PREREG_entity_search_generations.md par.6): Modell (None =
        # aus), Spec (None = Env-Default) und Sims (None = --sims); Pfad plus sha256
        # zusaetzlich in `label_model_file`/`label_spec_file`, die engine_config des
        # Chunk-Prozesses meldet `label_model`, `label_spec`, `label_sims`.
        "label_model": knobs.label_model,
        "label_spec": knobs.label_spec,
        "label_sims": knobs.label_sims,
        # par.7f: Blatt-Stichprobe (0 = aus); engine_config meldet `leaf_sample_k`.
        "leaf_sample_k": knobs.leaf_sample_k,
    }, recipe=_recipe_block, engine_config=_worker_cfg)

    # Nur der Rust-Aufruf unterscheidet sich je Modus; Fortschritt/Gruppierung/
    # Pickle teilen sich beide Pfade. MCTS = Heuristik-Suche; network = Netz-PUCT
    # (Priors vom Netz, Blatt immer per exaktem DFS-Solver), Policy-Target =
    # rohe Visit-Verteilung N/ΣN.
    has_model = bool(model)
    # DAgger: die Lehrer-Suchen laufen in derselben Partie, der Not-Deckel waechst mit.
    _timeout_sims = simulations + ((knobs.label_sims or simulations) if knobs.label_model else 0)
    timeout_secs = _chunk_timeout_secs(chunk, threads, _timeout_sims, has_model and mode == "mcts")
    # par.7f: jedes Blatt spielt nach der Hauptpartie im SELBEN Worker-Faden eine
    # weitere (Rest-)Partie; der Not-Deckel (hoechstens MAX_CHUNK_TIMEOUT_SECS)
    # waechst darum mit (1 + k). Der Herzschlag tickt in den Ausspielungen weiter
    # (gemeinsamer Zugzaehler), der primaere Kill-Trigger bleibt unberuehrt.
    if knobs.leaf_sample_k:
        timeout_secs *= 1 + knobs.leaf_sample_k
    print(start_banner(mode, model, num_games, simulations, c_puct, add_root_noise, deterministic,
                       record_rtv, threads, chunk, per_file, timeout_secs, knobs))

    def make_chunk(n, chunk_idx, pos_offset=0):
        # Task #71: je Chunk-VERSUCH eigene Zwischendateien (chunk_idx macht
        # den Pfad pro Versuch eindeutig) -- Rust schreibt hier den
        # Einzelspiel-Flush (JSONL) + Herzschlag hinein, der Supervisor kann
        # sie bei einem Kill zur Wiederherstellung lesen (siehe unten).
        progress_path = DATA_DIR / f".progress_{prefix}_c{chunk_idx}.jsonl"
        heartbeat_path = DATA_DIR / f".heartbeat_{prefix}_c{chunk_idx}.json"
        raw = _run_chunk_supervised(
            mode, model, n, simulations, c_puct, base_seed + chunk_idx, threads,
            f"{prefix}_c{chunk_idx}", add_root_noise, deterministic, record_rtv, timeout_secs,
            progress_path, heartbeat_path, knobs, seed_positions_offset=pos_offset,
        )
        return raw, progress_path, heartbeat_path

    # WICHTIG: In Chunks generieren statt in EINEM riesigen Rust-Aufruf. Das gibt
    # laufenden Fortschritt + ETA und hält den Speicher klein (sonst lägen bei
    # z.B. 3000 Spielen mehrere GB JSON im RAM). Die .pkl-Granularität (per_file,
    # Standard 10 Spiele/Datei) ist davon ENTKOPPELT.
    #
    # Keep-Awake (siehe Modul-Kommentar oben) umspannt GENAU den lang laufenden
    # Teil -- ab hier bis zum Lauf-Ende, auch bei Fehlern/Abbruch (`finally`),
    # damit Windows-Standby diesen mehrstündigen Batch nicht mehr killt.
    _keep_system_awake()
    try:
        t_start = time.time()
        done = 0
        total_steps = 0
        chunk_idx = 0
        consecutive_failures = 0
        buffer: list[dict] = []      # akkumulierte Steps für die nächste .pkl
        buffer_games = 0             # Anzahl Spiele im Buffer

        def _absorb_games(games: list[list[dict]]) -> None:
            """Übernimmt bereits gruppierte Spiele (aus `raw` ODER aus einer
            geretteten JSONL) ins gemeinsame `buffer`/`done`/`total_steps`-
            Tracking und flusht bei Bedarf -- EIN Pfad für beide Quellen
            (Task #71), damit sich Erfolgs- und Recovery-Fall nicht
            auseinanderentwickeln."""
            nonlocal done, total_steps, buffer, buffer_games
            for game_steps in games:
                buffer.extend(game_steps)
                buffer_games += 1
                done += 1
                total_steps += len(game_steps)
                if buffer_games >= per_file:
                    _flush(buffer, version_name, tag, done)
                    buffer, buffer_games = [], 0

        while done < num_games:
            n = min(chunk, num_games - done)
            # Seeding: pos_offset=done haelt die Stellungs-Zuordnung global.
            raw, progress_path, heartbeat_path = make_chunk(n, chunk_idx, pos_offset=done)
            chunk_idx += 1  # Seed für den nächsten Versuch (auch bei Retry) ändert sich immer.
            if raw is None:
                # Chunk gehängt/getötet -- Task #71: statt den GESAMTEN Chunk zu
                # verwerfen, die bereits per Einzelspiel-Flush geschriebenen
                # Partien aus der JSONL retten und nur noch den fehlenden Rest
                # neu anfordern (nächste Schleifen-Iteration verkleinert `n`
                # automatisch über `num_games - done`).
                recovered = _recover_partial_progress(progress_path)
                _cleanup_progress_files(progress_path, heartbeat_path)
                if recovered:
                    print(f"  ♻️  {len(recovered)}/{n} Spiele aus dem unterbrochenen Chunk "
                          f"gerettet -- fordere nur den Rest neu an.")
                    _absorb_games(recovered)
                    consecutive_failures = 0  # echter Fortschritt zählt nicht als Fehlschlag
                    continue
                consecutive_failures += 1
                if consecutive_failures > MAX_CONSECUTIVE_CHUNK_FAILURES:
                    raise SystemExit(
                        f"❌ {MAX_CONSECUTIVE_CHUNK_FAILURES} Chunks in Folge gehängt/abgebrochen -- "
                        "wahrscheinlich ein systematisches Problem (Modell, Threads), kein Einzelfall-Hänger. Abbruch."
                    )
                continue  # gleiche Ziel-Spielezahl `n`, aber neuer Seed durch bumped chunk_idx
            consecutive_failures = 0
            # Erfolgreicher Chunk: `raw` enthält bereits ALLES -- die parallel
            # geschriebene JSONL wird nicht mehr gebraucht.
            _cleanup_progress_files(progress_path, heartbeat_path)
            steps = json.loads(raw)
            # run_net_self_play hängt ans JSON einen reinen Diagnose-Record an
            # (perspective_divergence_diagnostics, gleiches Muster wie
            # stage3_diagnostics in arena.py) -- der ist KEIN Spielschritt: er hat
            # kein "state"-Feld (MosaicDataset würde beim Training mit KeyError
            # crashen) und würde von _group_by_game als eigenes Pseudo-Spiel
            # gezählt (verfälscht `done` und das per_file-Chunking). Hier
            # rausfiltern, bevor gruppiert/gepickelt wird.
            steps = [s for s in steps if "perspective_divergence_diagnostics" not in s]
            # GPU-Inferenzpfad-Messung (PREREG §19): gleiches additives Muster --
            # `batcher_diagnostics` ist nur angehängt, wenn `MOSAIC_INTERLEAVE_
            # ENABLED=1` einen Sammel-Faden fuer dieses Netz registriert hat
            # (siehe self_play.rs::run_net_self_play), sonst fehlt der Record
            # komplett und diese Zeile ist ein No-Op. Ausgabe hier statt stillem
            # Verwerfen, weil die Abnahme-Messung genau diese Zahl braucht
            # ("berichte den TATSAECHLICH erreichten mittleren Batch").
            for s in steps:
                if s.get("batcher_diagnostics"):
                    print(f"  📊 [Batcher] batches={s.get('batches')} rows={s.get('rows')} "
                          f"mean_batch={s.get('mean_batch'):.2f} max_batch_seen={s.get('max_batch_seen')}")
            steps = [s for s in steps if "batcher_diagnostics" not in s]
            # Blatt-Stichprobe (par.7f): EIN Diagnoseobjekt je Chunk mit allen
            # Blatt-Records, nur bei --leaf-sample-k > 0 vorhanden. Kein
            # Spielschritt -- vor dem Gruppieren heraus, sonst zaehlte es als
            # Pseudo-Spiel und landete im Korpus.
            leaf_records = [r for s in steps if s.get("leaf_sample_records")
                            for r in s.get("records", [])]
            steps = [s for s in steps if "leaf_sample_records" not in s]

            # Chunk in Spiele aufteilen und je `per_file` Spiele eine .pkl schreiben.
            _absorb_games(_group_by_game(steps))
            if leaf_records:
                _flush_leaf_samples(leaf_records, version_name, tag, done)

            elapsed = time.time() - t_start
            rate = done / elapsed if elapsed > 0 else 0.0
            eta_min = (num_games - done) / rate / 60 if rate > 0 else 0.0
            print(f"  ⏳ {done}/{num_games} Spiele | {rate:.2f} Spiele/s | "
                  f"{total_steps} Züge | ETA {eta_min:.1f} min")

        if buffer:   # Rest (< per_file Spiele) sichern
            _flush(buffer, version_name, tag, done)

        _wanduhr = time.time() - t_start
        print(f"\n✅ Fertig: {num_games} Spiele, {total_steps} Züge nach {_wanduhr:.1f}s")
        # cpu_s: die Partien laufen in `mp.Process`-KINDERN, `time.process_time()`
        # misst aber nur diesen Prozess -- eine Zahl daraus waere um eine
        # Groessenordnung zu klein. `os.times()` fuehrt Kinderzeiten, auf Windows
        # aber als 0. Also nur eintragen, wo sie wirklich gemessen ist, sonst
        # None. Eine plausible falsche Zahl ist schlechter als eine fehlende.
        _t = os.times()
        _kinder = _t.children_user + _t.children_system
        _append_laufzeit(version_name, run_timestamp, {
            "wanduhr_s": round(_wanduhr, 1),
            "cpu_s": round(_kinder + _t.user + _t.system, 1) if _kinder > 0 else None,
            "cpu_s_hinweis": None if _kinder > 0 else
                "nicht gemessen: os.times() fuehrt auf dieser Plattform keine Kinderzeiten",
            "threads": threads,
            "s_je_partie": round(_wanduhr / max(1, done), 3),
            "partien": done,
            "zuege": total_steps,
        })
    finally:
        _allow_system_sleep()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Mosaic-AI Self-Play (Rust-Hybrid)")
    parser.add_argument("--mode", type=str, required=True, choices=["mcts", "network"],
                        help="'mcts' für Heuristik-MCTS, 'network' für AlphaZero-Netz-PUCT")
    parser.add_argument("--model", type=str, default=None,
                        help="ONNX-Modell (Pflicht bei --mode network; bei --mode mcts optional -- "
                             "aktiviert dann Netz-Rundenübergangs-Labels, Zugentscheidungen bleiben "
                             "heuristisch). Dateiname genügt — wird im models/-Ordner gesucht, "
                             "z.B. alphazero_s100.onnx (oder ein voller Pfad)")
    parser.add_argument("--c-puct", dest="c_puct", type=float, default=1.5,
                        help="PUCT-Explorationskonstante (nur --mode network)")
    parser.add_argument("--heuristik-variante", dest="heuristik_variante", type=str,
                        default="hv1",
                        # KEIN `choices=`. Die Verengung gehoert in die ENGINE, nicht in
                        # argparse: dieses Skript ist auch der Treiber, mit dem ein
                        # EINGEFRORENES Artefakt seine Golden Probe reproduziert
                        # (tools/verify_frozen_heuristic.py --venv ruft genau diese Datei
                        # mit dem Python UND dem Wheel des Artefakts). Ein hv2-Artefakt
                        # bringt ein Wheel mit, das seine Variante kann -- eine
                        # argparse-Schranke im Repo haette es trotzdem abgewiesen und dem
                        # Artefakt seinen staerksten Beleg genommen. Genau das ist am
                        # 2026-08-27 passiert. Wer entscheidet: das GELADENE Wheel.
                        #
                        # Deshalb steht hier auch die NAMENS-UEBERSETZUNG nicht (Umbenennung
                        # 2026-08-28, tools/frozen_name_dialect.py): welchen Dialekt ein
                        # Artefakt-Wheel spricht, weiss nur der Treiber, der es startet.
                        # Er uebersetzt und uebergibt hier den fertigen Namen.
                        help="Heuristik-Variante fuer den mcts-Modus. Seit dem 2026-08-26 "
                             "gibt es nur noch eine spielbare: hv1 (bis zur Umbenennung am "
                             "2026-08-28 hiess sie 'v1'). Der zweite Zweig ist aus dem "
                             "Quellstand entfernt (PREREG_heuristic_v2_long_rows.md par.19). "
                             "Die mit hv2 (frueher 'v2huelle') erzeugten Korpora liegen "
                             "unveraendert in data/, und das Erzeuger-Artefakt laeuft auf "
                             "seinem mitgelieferten Wheel weiter "
                             "(models/frozen_heuristics/hv2_generator/). "
                             "Das Flag BLEIBT, damit ein alter Kampagnen-Aufruf laut "
                             "scheitert statt still etwas anderes zu erzeugen.")
    parser.add_argument("--rtv", action="store_true",
                        help="Task #85 (rtv-Ablation Phase 2): das teure "
                             "round_transition_value-Sampling an den vier Rundenübergängen "
                             "(Netz-Chance-Node-Sampling, ~81%% der Self-Play-Kosten laut "
                             "Task #80/#81) REAKTIVIEREN. Standard: AUS -- die #84/#85-Gating-"
                             "Evidenz zeigt, dass rtv im aktuellen Setup keine messbare "
                             "Spielstärke beiträgt (v13_nortv_best schlägt Champion "
                             "v12b_lr_best 171:129), aber ~3x Durchsatz kostet. Nur bei "
                             "--mode network oder --mode mcts --model wirksam (ohne Modell "
                             "wurde rtv nie berechnet). bootstrap_value bleibt in jedem Fall "
                             "erhalten.")
    parser.add_argument("--games", type=int, default=100, help="Anzahl Spiele")
    parser.add_argument("--sims", type=int, default=100,
                        help="Basis-Simulationen pro Zug. Bei --mode mcts weiterhin dynamisch "
                             "skaliert (mehr Optionen -> mehr Sims). Bei --mode network seit "
                             "DECOUPLE_NET_SIMS_FROM_ACTIONS=true (2026-07-21) die TATSAECHLICHE, "
                             "unskalierte Sims-Zahl -- dort explizit --sims 400 verwenden (Nutzer-"
                             "Budget-Vorgabe, ersetzt das alte dynamic_sims-Hochskalieren eines "
                             "kleineren Basiswerts).")
    parser.add_argument("--version", type=str, required=True, help="Versionsname, z.B. v0")
    parser.add_argument("--tag", type=str, default=None,
                        help="Optionaler Tag für parallele Läufe (z.B. 'a', 'b')")
    parser.add_argument("--threads", type=int, default=8,
                        help="Rust-Worker-Threads (0 = alle Kerne, Standard jetzt 8 statt alle Kerne -- "
                             "reduziert die Wahrscheinlichkeit lastabhängiger Gamma-Pruning-Hänger, "
                             "siehe round_transition_deep.rs-Fund). Ersetzt das alte --terminals.")
    parser.add_argument("--chunk", type=int, default=10,
                        help="Spiele pro Rust-Aufruf (Fortschritts-Granularität + Speicherlimit). "
                             "Bewusst klein (Standard 10, vorher 50) seit round_transition_deep.rs: "
                             "Gamma-Pruning macht einzelne Partien teuer/variabel (~100s+ im Schnitt, "
                             "live beobachtete Nachzügler deutlich länger) -- ein 50er-Chunk lieferte "
                             "keinerlei Fortschrittsanzeige, bis ALLE 50 Partien durch waren.")
    parser.add_argument("--per-file", dest="per_file", type=int, default=10,
                        help="Spiele pro .pkl-Datei (Standard 10, entkoppelt von --chunk)")
    parser.add_argument("--seed", type=int, default=None,
                        help="Basis-Seed (für reproduzierbare Läufe). Standard: zufällig.")
    parser.add_argument("--seed-positions", dest="seed_positions", default=None,
                        help="JSONL kuratierter Startstellungen (PREREG_start_position_seeding.md); "
                             "nur --mode network.")
    parser.add_argument("--depth", type=int, default=0,
                        help="(Kompatibilität; ignoriert — Rust bewertet Blätter exakt per Tiling-Solver)")
    parser.add_argument("--pcr-full-prob", dest="pcr_full_prob", type=float, default=None,
                        help="Task #14 PCR: Anteil Voll-Suche pro Zug (z.B. 0.25); "
                             "None/weggelassen = AUS (Bestandsverhalten). Nur --mode network.")
    parser.add_argument("--value-only", dest="value_only", action="store_true",
                        help="v20-Zwei-Klassen-Schwarm: Partie liefert NUR Value-Material -- "
                             "jeder Zug laeuft mit dem --sims-Budget, alle Policy-Ziele werden "
                             "als ungueltig markiert (policy_target_valid=false). Aequivalent zu "
                             "--pcr-full-prob 0 --pcr-cheap-sims <--sims>; nicht mit "
                             "--pcr-full-prob kombinierbar. Nur --mode network.")
    parser.add_argument("--pcr-cheap-sims", dest="pcr_cheap_sims", type=int, default=150,
                        help="Task #14 PCR: Sim-Budget der Sparsuche (Default 150; "
                             "GUMBEL_TOP_M skaliert automatisch mit).")
    parser.add_argument("--no-root-noise", action="store_true",
                        help="Dirichlet-Wurzel-Rauschen abschalten (nur --mode network; Standard: an). "
                             "Diagnose-Flag fuer den Stufe-2-0:0-Test, siehe evaluations/stage2_investigation.md")
    parser.add_argument("--deterministic", action="store_true",
                        help="Immer den meistbesuchten Zug spielen statt visit-proportional zu sampeln "
                             "(nur --mode network; Standard: aus, also normales Sampling). Diagnose-Flag, "
                             "um rauschfreie Trajektorien wie in der Arena aufzuzeichnen -- siehe "
                             "evaluations/stage2_investigation.md. NICHT fuer reguläre Trainingsdaten-"
                             "Generierung gedacht (weniger Zustandsvielfalt).")
    parser.add_argument("--tau-argmax-from-move", dest="tau_argmax_from_move", type=int, default=0,
                        help="PREREG_search_path_remeasurements.md, Messung 3 (τ-Annealing): ab dem N-ten "
                             "Halbzug EINER Partie (1-basiert, beide Spieler zusammen gezählt) wird "
                             "statt visit-proportional zu sampeln der argmax der Besuchsverteilung "
                             "gespielt -- frühe Züge bleiben τ=1 (Sampling, Bestandsverhalten). "
                             "Vorab-Festlegung im PREREG: 30 (grob Runde 1+). Default 0 = AUS "
                             "(Bestandsverhalten, durchgehend Sampling). Setzt NUR "
                             "MOSAIC_TAU_ARGMAX_FROM_MOVE für den Rust-Aufruf, siehe net_mcts.rs. "
                             "Nur bei --mode network wirksam; Runde 5 bleibt davon unberührt "
                             "(Alpha-Beta-exakt, round5.rs).")
    parser.add_argument("--deviate-prob", dest="deviate_prob", type=float, default=0.0,
                        help="PREREG_start_position_seeding.md par.9c, Weg C (KataGo, Wu 2019, "
                             "Anhang D): Wahrscheinlichkeit je Partie, dass GENAU EIN "
                             "Drafting-Zug von dem abweicht, was die Suche gespielt haette. "
                             "WO abgewichen wird, ist kein Knopf: Runde und Index innerhalb "
                             "der Runde kommen aus der GEMESSENEN Verteilung (par.9h, fest in "
                             "self_play.rs). An dieser Stelle werden mehrere legale Aktionen "
                             "gleichverteilt gezogen, jede bekommt EINE Netzbewertung ihres "
                             "Folgezustands, die beste wird gespielt; danach laeuft die Partie "
                             "normal weiter. Es entsteht KEINE zweite Partie und kein zweiter "
                             "Datensatzstrom -- das Policy-Ziel des Records bleibt die "
                             "Besuchsverteilung der regulaeren Suche. KataGo faehrt 0.05. "
                             "Default 0.0 = AUS (Bestandsverhalten, bitidentisch: es wird keine "
                             "einzige zusaetzliche Zufallszahl gezogen). Setzt NUR "
                             "MOSAIC_DEVIATE_PROB fuer den Rust-Aufruf, siehe self_play.rs. "
                             "Nur bei --mode network wirksam.")
    parser.add_argument("--deviate-candidates", dest="deviate_candidates", type=int, default=6,
                        help="Weg C: wie viele legale Aktionen an der Abweichungsstelle "
                             "gleichverteilt gezogen werden (jede kostet EINE Netzbewertung). "
                             "KataGo zieht 3 bis 10; wir nehmen einen festen Wert, das spart "
                             "eine zweite Zufallsquelle und macht die Kosten je Abweichung "
                             "vorhersagbar. Muss >= 2 sein. Default 6. Setzt NUR "
                             "MOSAIC_DEVIATE_CANDIDATES.")
    parser.add_argument("--action-temp", dest="action_temp", type=int, default=0,
                        help="Arme S2/S5 (PREREG_v25_window.md par.14): aktionsabhaengige "
                             "Temperatur fuer die ZUGWAHL im Netz-Self-Play. 0 = aus "
                             "(Bestand: Zugwahl proportional zu den rohen Besuchszahlen, "
                             "bitidentisch), 1 = Staffel wie im Heuristik-Pfad (mehr als "
                             "50 gueltige Aktionen -> T 0,7; mehr als 15 -> 0,4; sonst 0,15), "
                             "2 = glatte Form (par.14d/14g): logarithmisch von T 0,2 bei 2 Aktionen "
                             "bis 0,8 bei 72, ausserhalb gekappt. In beiden Faellen werden die "
                             "Gewichte visits^(1/T); das Policy-ZIEL bleibt die "
                             "completed-Q-Verteilung. Setzt NUR MOSAIC_ACTION_TEMP.")
    parser.add_argument("--excursion-prob", dest="excursion_prob", type=float, default=0.0,
                        help="PREREG_start_position_seeding.md par.9f, Weg B (Ausflug): "
                             "Wahrscheinlichkeit je Partie, dass ueberhaupt ein Ausflug entsteht "
                             "-- eine ZWEITE, vollstaendige Partie ab einer per gewichtetem "
                             "Reservoir gezogenen Abzweigstelle (Gewicht = Rundenprofil * "
                             "Aktionszahl an diesem Halbzug). Die Hauptpartie laeuft von der "
                             "Abzweigstelle unbeirrt weiter; der Ausflug liefert eigene Records "
                             "mit eigener game_id (Suffix _x1) und kommt ZUSAETZLICH zur "
                             "Hauptpartie, nicht statt ihr. Default 0.0 = AUS (bitidentisch: es "
                             "wird keine einzige zusaetzliche Zufallszahl gezogen und kein "
                             "Zustand geklont). Setzt NUR MOSAIC_EXCURSION_PROB fuer den "
                             "Rust-Aufruf, siehe self_play.rs. Nur bei --mode network wirksam.")
    parser.add_argument("--excursion-profile", dest="excursion_profile", type=str, default=None,
                        help="Weg B: Rundenprofil der Abzweig-Gewichte, fuenf Kommazahlen "
                             "(Runde 1..5, z.B. '1,0.92,0.67,0.33,0'). Default None laesst "
                             "MOSAIC_EXCURSION_PROFILE UNGESETZT -- Rust faellt dann auf "
                             "envelope::ENVELOPE_PROFILE_DEFAULT zurueck (dieselbe Kurve, aus "
                             "der Verlaesslichkeit des Value-Kopfs je Runde hergeleitet, "
                             "PREREG_geometric_envelope.md par.8.5). EIGENER Knopf, gewichtet "
                             "NUR die Reservoir-Abzweigstelle, nicht Suche/Tiling wie "
                             "MOSAIC_ENVELOPE_PROFILE.")
    parser.add_argument("--start-slot-random-p", dest="start_slot_random_p", type=float, default=0.0,
                        help="PREREG_start_dome_choice.md par.9b / PREREG_v29_window.md par.6b "
                             "(Startkuppel-Streuung): Wahrscheinlichkeit JE PARTIE UND JE SPIELER "
                             "unabhaengig, dass der Slot der Startkuppel gleichverteilt aus den "
                             "freien Slots des 3x3-Rasters gezogen wird statt von der Handregel "
                             "gelegt; Platte und Rotation waehlt die Handregel weiter, nur in "
                             "diesem Slot. Zweck ist die ABDECKUNG des Zustandsraums, den ein "
                             "Gegner mit anderer Regel erzeugt -- nicht, einen besseren Slot zu "
                             "lernen (Stufe 0 hat gemessen: der Bestandsslot (0,0) ist der "
                             "beste). Der Start-Record einer gestreuten Setzung traegt "
                             "policy_target_valid=false und start_slot_randomized=true; die "
                             "Value-Labels bleiben gueltig, genau das ist der Zweck. Default 0.0 "
                             "= AUS (bitidentisch: keine zusaetzliche Zufallszahl, kein "
                             "zusaetzliches Record-Feld). Setzt NUR MOSAIC_START_SLOT_RANDOM_P "
                             "fuer den Rust-Aufruf, siehe self_play.rs. Wirkt in beiden Modi; "
                             "MOSAIC_START_SLOT_P0/P1 hat Vorrang, wenn gesetzt.")
    parser.add_argument("--return-order-random-p", dest="return_order_random_p", type=float,
                        default=0.0,
                        help="PREREG_dome_return_order.md par.11/par.11a/par.11b "
                             "(Rueckgabe-Streuung): "
                             "Wahrscheinlichkeit JE RUECKGABE mit mindestens DREI Restplatten "
                             "(par.11b: bei zwei laesst sich die Reihenfolge nicht gestalten) "
                             "und NUR IN DEN RUNDEN 1 BIS 4 (in Runde 5 folgt die Endwertung, "
                             "eine zurueckgelegte Platte kommt nie wieder an die Reihe), "
                             "dass deren Reihenfolge unter dem Kuppelstapel zufaellig gemischt "
                             "wird statt in Ziehreihenfolge zurueckzugehen. ACHTUNG: par.11b "
                             "will die Muenze EINMAL JE PARTIE (eine per Reservoir gezogene "
                             "Gelegenheit); gebaut ist bis auf Weiteres die Muenze je "
                             "Rueckgabe, die effektive Partie-Rate liegt also deutlich ueber p. "
                             "Gemischt wird der "
                             "GANZE Rest, auch bei langen Ziehserien -- der Deckel "
                             "RETURN_ORDER_MAX_PERMUTED gilt nur fuers Aufzaehlen von "
                             "Kandidaten, nicht fuer eine einzelne Zufallspermutation. Zweck ist "
                             "die VARIANZ im Korpus: heute ist die Reihenfolge konstant die "
                             "Ziehreihenfolge, deshalb hat das Netz nie gelernt, dass sie etwas "
                             "bedeutet, und ein A/B am fertigen Netz konnte nichts zeigen "
                             "(par.10, Henne-Ei). Anders als bei der Startkuppel bleibt "
                             "policy_target_valid GUELTIG -- zufaellig ist nur ein Nebenaspekt "
                             "desselben Zuges, und die Reihenfolge hat gar keine "
                             "Policy-Dimension. Der Record traegt return_order_randomized=true, "
                             "sobald die Muenze gefallen ist (auch wenn die Ziehung die "
                             "Ziehreihenfolge trifft). Default 0.0 = AUS (bitidentisch: keine "
                             "zusaetzliche Zufallszahl, kein zusaetzliches Record-Feld). Setzt "
                             "NUR MOSAIC_RETURN_ORDER_RANDOM_P fuer den Rust-Aufruf, siehe "
                             "self_play.rs. Der Zufall kommt aus dem je Entscheid ABGELEITETEN "
                             "Strom (derive_search_seed), nicht aus dem Partie-RNG -- dessen "
                             "Strom verschiebt sich dadurch nicht, der Lauf bleibt "
                             "seed-reproduzierbar.")
    parser.add_argument("--spec", type=str, default=None,
                        help="Such-Spec-Datei models/<name>.spec.json (Schema: "
                             "implicit_minimax_alpha, long_row_init_shaping_w, "
                             "heuristik_variante -- alle PFLICHT, unbekannte Felder sind ein "
                             "harter Fehler). EIN Spec fuer beide Seiten, weil im Self-Play "
                             "beide Seiten dasselbe Netz sind. Default None = "
                             "SearchConfig::from_env(), byte-identisches Bestandsverhalten. "
                             "Von PREREG_implicit_minimax_backup.md par.3a fuer den "
                             "Self-Play-Arm verlangt: der Knopf gehoert an den Lauf, nicht in "
                             "die Prozess-Umgebung. Nur --mode network.")
    parser.add_argument("--tie-mirror-p", dest="tie_mirror_p", type=float, default=None,
                        help="PREREG_tie_mirror.md (Spiegelknopf, Nutzer 2026-09-26: '50:50 "
                             "Aufteilung im self play'): Wahrscheinlichkeit JE PARTIE, dass die "
                             "deterministischen Gleichstandsregeln (Huellenwahl, Tiling-Zelle) "
                             "nach RECHTS kippen; die Muenze kommt aus dem Partie-Seed "
                             "(tie_mirror.rs), der Partie-RNG bleibt unberuehrt. Setzt NUR "
                             "MOSAIC_TIE_MIRROR_P fuer den Rust-Aufruf. Default None = Variable "
                             "UNBERUEHRT (Bestand: aus, ausser Kette/Shell setzt sie). Nur "
                             "--mode network (run_net_self_play).")
    parser.add_argument("--label-rng-split", dest="label_rng_split", action="store_true",
                        help="Code-Review 2026-09-26 #13: rtv- und Bootstrap-Labels ziehen aus "
                             "einem eigenen, aus dem Partie-Seed abgeleiteten Strom statt aus dem "
                             "Partie-RNG (self_play.rs label_rng). AENDERT Self-Play-Bytes. Setzt "
                             "MOSAIC_LABEL_RNG_SPLIT=1; ohne Flag bleibt die Variable unberuehrt.")
    parser.add_argument("--excursion-reshuffle", dest="excursion_reshuffle", action="store_true",
                        help="Code-Review 2026-09-26 #14: am Abzweig eines Ausflugs (Weg B, "
                             "--excursion-prob) mit dem Ausflug-RNG neu mischen, was KEINER der "
                             "beiden Spieler kennt (self_play.rs reshuffle_hidden_world_for_"
                             "excursion). Setzt MOSAIC_EXCURSION_RESHUFFLE=1; ohne Flag bleibt "
                             "die Variable unberuehrt.")
    parser.add_argument("--excursion-kl-weight", dest="excursion_kl_weight", action="store_true",
                        help="PREREG_targeted_branching.md par.7: der Ausflug (Weg B, "
                             "--excursion-prob) zieht seine Abzweigstelle mit Gewicht Rundenprofil "
                             "x Policy-Diskrepanz KL(completed-Q-Ziel || Prior) statt Rundenprofil x "
                             "Aktionszahl und schreibt `branch_kl` an den ersten Ausflug-Record. "
                             "Setzt MOSAIC_EXCURSION_KL_WEIGHT=1; ohne Flag bleibt die Variable "
                             "unberuehrt.")
    parser.add_argument("--dome-dice", dest="dome_dice", action="store_true",
                        help="PREREG_asymmetric_selfplay.md par.2/par.3a, Klasse W (Wuerfel-"
                             "Kuppelplatten): je Partie ist EINE Seite (Hash aus dem Partie-Seed) "
                             "die Wuerfel-Seite. Waehlt ihre normale Suche eine Plattenaktion, "
                             "wuerfelt die Engine Quelle, Platte bzw. Stapeltiefe (Deckel R2 7, R3 3) "
                             "und Rotation; den Platz sucht eine eigene deterministische Suche "
                             "(--dome-dice-sims). Die Teilschritte schreiben keine Records; neue "
                             "Record-Felder dome_dice_side, forced_domes_before, dice_trigger, "
                             "dome_dice_cost. Setzt MOSAIC_DOME_DICE=1 (ohne Flag 0). Nur --mode "
                             "network, nicht mit --excursion-prob > 0 (F8).")
    parser.add_argument("--dome-dice-sims", dest="dome_dice_sims", type=int, default=600,
                        help="Klasse W: Sim-Budget der Platzsuche des erzwungenen Plattenzugs "
                             "(Prereg par.2: 600). Setzt MOSAIC_DOME_DICE_SIMS; wirkt nur mit "
                             "--dome-dice.")
    parser.add_argument("--dome-dice-last-round", dest="dome_dice_last_round", type=int, default=4,
                        help="PREREG_asymmetric_selfplay.md par.5d (Eroeffnungs-Wuerfel): letzte "
                             "Runde 1..4, in der die Wuerfel-Seite wuerfelt; danach legt sie Platten "
                             "normal, auch im Suchbaum. Default 4 = alle Plattenrunden (Bestand). "
                             "Record-Feld dice_phase (Runde <= Grenze) auf jedem Record einer "
                             "W-Partie. Setzt MOSAIC_DOME_DICE_LAST_ROUND; nur mit --dome-dice "
                             "von 4 verschieden.")
    parser.add_argument("--dome-dice-place-eps", dest="dome_dice_place_eps", type=float, default=0.0,
                        help="PREREG_asymmetric_selfplay.md par.5d3 Punkt 1: Platzwahl der Wuerfel-Seite "
                             "mit eps-Spielraum; unter den besuchten Plaetzen mit Q >= Q_best - eps wird "
                             "gleichverteilt aus dem Wuerfelstrom gezogen. 0 = Bestand (Platz der Suche). "
                             "Record-Feld dice_place_eps_pick. Setzt MOSAIC_DOME_DICE_PLACE_EPS; nur mit "
                             "--dome-dice.")
    parser.add_argument("--dome-dice-prior-temp", dest="dome_dice_prior_temp", type=float, default=0.0,
                        help="PREREG_asymmetric_selfplay.md par.5d3 Punkt 2: Quellenregel prior_tempered, "
                             "die Wahl unter Auslageplaetzen und oberster Stapelplatte folgt "
                             "softmax(ln prior / T) des Netzes; im Suchbaum dieselbe Regel. 0 = Bestand "
                             "(gleichverteilt). Setzt MOSAIC_DOME_DICE_PRIOR_TEMP; nur mit --dome-dice.")
    parser.add_argument("--tau-tiebreak-q", dest="tau_tiebreak_q", type=int, default=0,
                        choices=(0, 1, 2),
                        help="PREREG_asymmetric_selfplay.md par.5e1: Stichentscheid der gespielten "
                             "Aktion im tau-Zweig (ab --tau-argmax-from-move). 0 = Bestand (argmax der "
                             "Besuche, Gleichstand erster Eintrag), 1 = Besuche, dann Q, 2 = hoechstes Q "
                             "unter den Halving-Ueberlebenden. Policy-Ziel unberuehrt. Setzt "
                             "MOSAIC_TAU_TIEBREAK_Q (Env-Default eines fehlenden Spec-Felds).")
    parser.add_argument("--label-model", dest="label_model", type=str, default=None,
                        help="DAgger-Lehrer (PREREG_entity_search_generations.md par.6): ONNX eines zweiten "
                             "Netzes. Der Schueler (--model) spielt jeden Zug unveraendert; an jeder "
                             "Drafting-Entscheidung (und der gesuchten Startsetzung) sucht der Lehrer "
                             "zusaetzlich auf dem exakten Partiezustand (eigener Zufallsstrom), der Record "
                             "traegt Lehrer-Policy, -root_q, -root_child_q und label_source. Wertziele und "
                             "Tiling bleiben die der Schueler-Partie. Nur --mode network; nicht mit "
                             "--dome-dice, --excursion-prob > 0, "
                             "--pcr-full-prob. Setzt MOSAIC_LABEL_MODEL (ohne Flag leer = aus).")
    parser.add_argument("--label-spec", dest="label_spec", type=str, default=None,
                        help="DAgger-Lehrer: Such-Spec des Lehrers (ohne Flag Env-Default wie --spec ohne "
                             "Wert). Nur mit --label-model. Setzt MOSAIC_LABEL_SPEC.")
    parser.add_argument("--label-sims", dest="label_sims", type=int, default=None,
                        help="DAgger-Lehrer: Sims der Lehrer-Suchen (ohne Flag = --sims). Nur mit "
                             "--label-model. Setzt MOSAIC_LABEL_SIMS.")
    parser.add_argument("--leaf-sample-k", dest="leaf_sample_k", type=int, default=0,
                        help="PREREG_entity_value_metric_validation.md par.7f: Blatt-Stichprobe der "
                             "Suche. Je Partie k Suchknoten (Reservoir ueber alle Drafting-Suchen), "
                             "jeder nach der Hauptpartie mit neu gemischter verdeckter Welt und den "
                             "Einstellungen der Hauptpartie ausgespielt; ein Record je Blatt nach "
                             "data/leafsample/leafsample_*.pkl, nie in den Korpus. 0 = AUS (Standard, "
                             "bitgleich). Nur --mode network. Setzt MOSAIC_LEAF_SAMPLE_K.")
    parser.add_argument("--tau-tiebreak-side", dest="tau_tiebreak_side", action="store_true",
                        help="PREREG_asymmetric_selfplay.md par.5e1 Frage 3: der Modus aus "
                             "--tau-tiebreak-q gilt je Partie nur fuer EINE Seite (Hash aus dem "
                             "Partie-Seed), die andere spielt Modus 0. Record-Feld tiebreak_side auf "
                             "jedem Record. Setzt MOSAIC_TAU_TIEBREAK_SIDE=1 (ohne Flag 0). Nur --mode "
                             "network, verlangt Modus 1 oder 2, nicht mit --dome-dice oder "
                             "--excursion-prob > 0.")
    # Rezeptdatei: EIN zusaetzlicher Schritt statt `parser.parse_args()`. Ohne
    # --recipe ist `apply_to_parser` ein normaler parse_args (plus die zwei
    # Flags --recipe/--class), `_recipe_overrides` bleibt leer.
    try:
        args, _recipe_overrides = apply_to_parser(
            parser, None,
            _RECIPE_PRE["recipe"] if _RECIPE_PRE else None,
            _RECIPE_PRE["class"] if _RECIPE_PRE else None,
            tool="self_play")
    except RecipeError as e:
        parser.error(str(e))
    # `apply_to_parser` hebt `required` fuer Rezept-dests auf; ein Rezept mit
    # null (Platzhalter) darf daraus keinen Lauf ohne Pflichtwert machen.
    for _dest, _flag in (("mode", "--mode"), ("version", "--version")):
        if getattr(args, _dest) is None:
            parser.error(f"{_flag} fehlt (im Rezept null oder nicht gesetzt)")
    # Ein Rezeptlauf ohne Seed waere nicht reproduzierbar -- und im Entwurf
    # steht der Seed absichtlich als Platzhalter null. Ohne Rezept bleibt der
    # zufaellige Seed der Bestand.
    if _RECIPE_PRE and args.seed is None:
        parser.error("--seed fehlt: im Rezept ist der Seed null (Platzhalter) -- eintragen "
                     "oder --seed angeben (erscheint dann als Abweichung im Manifest)")

    _resolved_pcr_full_prob, _resolved_pcr_cheap_sims = resolve_cli_knobs(args)

    generate_data(
        mode=args.mode,
        num_games=args.games,
        simulations=args.sims,
        version_name=args.version,
        tag=args.tag,
        threads=args.threads,
        chunk=args.chunk,
        seed=args.seed,
        per_file=args.per_file,
        model=args.model,
        c_puct=args.c_puct,
        add_root_noise=not args.no_root_noise,
        deterministic=args.deterministic,
        record_rtv=args.rtv,
        pcr_full_prob=_resolved_pcr_full_prob,
        pcr_cheap_sims=_resolved_pcr_cheap_sims,
        tau_argmax_from_move=args.tau_argmax_from_move,
        seed_positions=args.seed_positions,
        heuristik_variante=args.heuristik_variante,
        spec=args.spec,
        deviate_prob=args.deviate_prob,
        deviate_candidates=args.deviate_candidates,
        action_temp=args.action_temp,
        excursion_prob=args.excursion_prob,
        excursion_profile=args.excursion_profile,
        start_slot_random_p=args.start_slot_random_p,
        return_order_random_p=args.return_order_random_p,
        tie_mirror_p=args.tie_mirror_p,
        label_rng_split=args.label_rng_split,
        excursion_reshuffle=args.excursion_reshuffle,
        excursion_kl_weight=args.excursion_kl_weight,
        dome_dice=args.dome_dice,
        dome_dice_sims=args.dome_dice_sims,
        dome_dice_last_round=args.dome_dice_last_round,
        tau_tiebreak_side=args.tau_tiebreak_side,
        tau_tiebreak_q=args.tau_tiebreak_q,
        dome_dice_place_eps=args.dome_dice_place_eps,
        dome_dice_prior_temp=args.dome_dice_prior_temp,
        label_model=args.label_model,
        label_spec=args.label_spec,
        label_sims=args.label_sims,
        leaf_sample_k=args.leaf_sample_k,
        recipe_info=(None if _RECIPE_PRE is None else
                     {"recipe": _RECIPE_PRE["recipe"], "class": _RECIPE_PRE["class"],
                      "overrides": _recipe_overrides}),
    )
