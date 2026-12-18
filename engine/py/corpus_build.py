# -*- coding: utf-8 -*-
"""Korpus-Bau: aus Partie-Records werden die Trainings-Arrays.

Herausgeloest aus `MosaicDataset.__init__` (corpus_dataset.py). Der Konstruktor
ist seither nur noch Ablaufsteuerung (Cache-Pfad, Laden ODER Bauen, Schreiben);
die Bauschleife selbst steht hier. Der Rumpf ist zeilenweise der bisherige,
verhaltensneutral: gleiche Operationen, gleiche Reihenfolge, gleiche dtypes.

Was hier liegt:
- `build_record_arrays`: Records -> Arrays (Vorbereitung der Bootstrap-Arme,
  die Schleife je Record, Umwandlung in numpy-Arrays), ohne Packen.
- `pack_storage_arrays`: Bitpacking von masks/planes (RAM-Optimierung v21).

Alle Eingaben kommen ausdruecklich als Parameter; die Schalter (`*_active`,
Klasse W, Tiling-Zellziel) liest `MosaicDataset.__init__` EINMAL je Bau und
reicht sie durch, dieselbe Quelle wie die Cache-Schluessel. `td_lambda` wird
aus `corpus_dataset` durchgereicht (Zugriff zur Aufrufzeit, damit ein Patch
auf `corpus_dataset.TD_LAMBDA` wie bisher wirkt).

NEUE KORPUS-ARME gehoeren NICHT als Zweig in die Schleife unten, sondern in
einen eigenen Baustein (CLAUDE.md, "Ausfuehrungsdateien wachsen nicht mit
jedem Arm"); hier kommt hoechstens ein Aufruf hinzu.

Abhaengigkeit: dieses Modul importiert aus `corpus_dataset` (Hilfsfunktionen
der Ziele). `corpus_dataset` importiert dieses Modul erst im Konstruktor
(Funktions-Import), daher kein Importzyklus.
"""

import math
import os

import numpy as np

from config import NUM_ACTIONS
from corpus_dataset import (
    _bootstrap_coherence_mode,
    _cache_f32_active,
    _destretch_prob,
    _is_policy_carrier,
    _pack_bits,
    _pack_planes,
    _ranking_topk_pairs,
    asymmetric_policy_masked,
    dice_phase_value_weight,
    effective_margin_of_step,
    final_margin_of_step,
    margin_now_of_step,
    moon_target_from_policy,
    restrict_mask_to_dice_place_ids,
    tiling_cell_policy_distribution,
)
from chip_policy_target import chip_policy_apply
from chip_stage_target import (chip_stage_target_enabled, chip_conditional_target,
                               chip_stage_apply_root, chip_stage_append_rows)
from corpus_io import load_records_fh as _load_records_fh
from neural_net import (
    LEGACY_STRETCHED_PREFIXES,
    POLICY_TARGET_SHARPEN_EXPONENT,
    RANKING_TOPK,
    V20_CARRIER_SHORTCUT_PREFIXES,
    VALUE_SCALE,
    _IGNORE_PTV,
    action_to_id,
    state_to_planes,
    state_to_tensor,
)
from trajectory_bootstrap import (
    confidence_bootstrap_value,
    format_margin_counts,
    format_trajectory_counts,
    margin_bootstrap_value,
    mixed_bootstrap_value,
    trajectory_bootstrap_values,
    trajectory_confidence_values,
    trajectory_lambda_values,
)


def build_record_arrays(files, *, encoder, value_target_variant, moon_target_source,
                        policy_carrier_set, carrier_prefixes, block_mode, td_lambda,
                        final_margin_active, margin_dist_active, root_margin_active,
                        value_weights_active, mask_dice_trigger,
                        tiling_cell_policy, chip_policy=False):
    """Liest `files` und baut die Zielarrays; Rueckgabe `(arrays, traj_counts)`.

    `arrays`: dict Feldname -> numpy-Array (Schluessel = Dataset-Name im Cache,
    gleich dem Attributnamen am `MosaicDataset`): states, policies, values,
    masks, moon_order_targets, policy_weights, points_forecast, rounds, root_q,
    root_q_mask, opp_points_forecast, opp_points_mask, values_wdl, wdl_outcome,
    ranking_action_ids, ranking_child_q, ranking_mask; dazu die Knopf-Felder
    final_margin, margin_eff_final, margin_now, root_margin_mean,
    root_margin_sq_mean, value_weights und planes (je None, wenn nicht aktiv).
    `masks` und `planes` sind hier noch UNGEPACKT (siehe `pack_storage_arrays`).

    `block_mode`: baut diese Instanz EINEN Datei-Block (`cache_path_override`),
    dann tragen die Records `pol_w` ohne Traeger-Maske. `traj_counts`: Zaehlung
    der Bootstrap-Quellen je Runde oder None (ohne gesetzte Quelle).
    """
    _CIDX = {'blau':0,'gelb':1,'rot':2,'schwarz':3,'türkis':4}
    # Arm K EINMAL je Korpus-Aufbau aufloesen (nicht je Record): der
    # Knopf ist eine Zieldefinition, keine Schleifen-Groesse. Die
    # Ansage im Log ist Pflicht -- ein Label-Umbau, den man dem Lauf
    # nicht ansieht, ist genau der stille Knopf aus par.3b.3.
    bootstrap_coherence = _bootstrap_coherence_mode()
    if bootstrap_coherence != "off":
        print(f"🔧 Arm K aktiv: MOSAIC_BOOTSTRAP_COHERENCE={bootstrap_coherence} "
              f"-- Bootstrap-Paare werden vor dem TD-Blend auf Summe 1 normiert.",
              flush=True)
    # par.12a (Arm v35-b03) und par.19 (Arme v35-b11 bis b15):
    # Bootstrap-Quelle im WDL-Ziel, EINMAL je Bau aufgeloest, aus
    # derselben Pruefstelle wie beide Cache-Schluessel
    # (`file_cache_key._bootstrap_variant_config`). None = Bestand
    # (Netz-Rollout `bootstrap_value`).
    from file_cache_key import (TD_LAMBDA_DEFAULT, _bootstrap_margin_scale_key,
                                _bootstrap_variant_config)
    bootstrap_variant = _bootstrap_variant_config()
    _bv_cfg = bootstrap_variant or {}
    # Obergrenze k der Quelle 'trajectory' (b03/b05/b06, b13, b15), sonst None.
    bootstrap_horizon = _bv_cfg.get("horizon")
    # par.19.3 (b13): Mischanteil der Trajektorie gegen den Rollout.
    bootstrap_traj_mix = _bv_cfg.get("mix")
    # par.19.5 (b15): Skala s des Konfidenzgewichts.
    bootstrap_traj_conf_scale = _bv_cfg.get("conf_scale")
    # par.19.1/par.19.2 (b11/b12): lambda des Pfad-Mittels, Gegnerstellungen.
    bootstrap_traj_lambda = _bv_cfg.get("traj_lambda")
    bootstrap_traj_opponent = bool(_bv_cfg.get("opponent"))
    # par.14 (Arm v35-b04): Margen-Bootstrap, Skala b in Punkten
    # (kanonischer String fuer Marker und Log, float fuer die Formel).
    bootstrap_margin_scale_str = _bootstrap_margin_scale_key()
    bootstrap_margin_scale = _bv_cfg.get("margin_scale")
    # Zaehlung je Runde: [aus der Quelle (spaeterer Record, Pfad-Mittel
    # bzw. Marge), aus dem Ausgang, ohne bootstrap_value (Bestand:
    # Ausgang ohne Blend)] -- nur vollstaendige Partien, nur mit
    # gesetzter Quelle.
    traj_counts = {} if bootstrap_variant is not None else None
    if bootstrap_variant is not None:
        # Arm K normiert ein Bootstrap-PAAR beider Seiten; keine der
        # Quellen liefert ein Paar. Die Kombination hat keine Bedeutung
        # -- harter Abbruch statt einer still gewaehlten Lesart.
        if bootstrap_coherence != "off":
            raise ValueError(
                f"MOSAIC_BOOTSTRAP_SOURCE={bootstrap_variant['source']} ist mit "
                f"MOSAIC_BOOTSTRAP_COHERENCE={bootstrap_coherence} nicht kombinierbar "
                "(die Quelle liefert kein Bootstrap-Paar zum Normieren).")
        # Log nennt Quelle und Knoepfe statt eines Arm-Namens (dieselbe
        # Quelle kann mehrere Arme tragen).
        _bv_knobs = ", ".join(
            f"{k}={v}" for k, v in _bv_cfg.items()
            if k != "source" and v not in (None, False))
        print(f"🔧 Bootstrap-Quelle aktiv: MOSAIC_BOOTSTRAP_SOURCE={bootstrap_variant['source']} "
              f"({_bv_knobs}), TD_LAMBDA={td_lambda} -- WDL-Bootstrap aus dieser Quelle, "
              f"ohne Stuetzstelle der Ausgang.", flush=True)
    elif td_lambda != TD_LAMBDA_DEFAULT:
        # par.19.4 (b14a) ohne Quellenwechsel waere zulaessig; die
        # Zeile macht den Knopf im Log sichtbar.
        print(f"🔧 TD_LAMBDA={td_lambda} (MOSAIC_TD_LAMBDA, Bestand 0.5).", flush=True)
    states_l, policies_l, values_l, masks_l, moon_l = [], [], [], [], []
    polw_l = []  # Policy-Loss-Gewicht je Sample (1=Drafting, 0=Tiling/Start)
    points_l = []  # Aux-Ziel: Punktestand-Prognose (siehe VALUE_SCHEMA_VERSION oben)
    rounds_l = []  # Rundennummer je Sample (Task #15 B: rundenselektive Loss-Gewichtung)
    root_q_l = []       # λ-Misch-Experiment: roher Root-Suchwert, remapped [-1,1]
    root_q_mask_l = []  # 1.0 = root_q vorhanden (echte Suche geloggt), sonst 0.0
    opp_points_l = []       # Task #28: reine Gegner-Punkteprognose (siehe OPP_POINTS_CACHE_FIELDS)
    opp_points_mask_l = []  # 1.0 = echter Wert (scores/winner vorhanden), sonst 0.0
    ranking_ids_l = []   # Schema 19: Top-K Geschwister-Aktions-IDs (RANKING_CACHE_FIELDS)
    ranking_q_l = []     # Schema 19: zugehoerige Q-Werte, [0,1], fp16
    ranking_mask_l = []  # Schema 19: 1.0 = Geschwister-Set vorhanden UND pol_w>0
    value_wdl_l = []    # Task #34: Gewinnwahrscheinlichkeit [0,1] (siehe WDL_CACHE_FIELDS)
    wdl_outcome_l = []  # Task #34: roher Spielausgang 0.0/1.0, -1.0 = unbekannt
    # E2-Arm: rohe Endmarge (Punkte, Sicht des Ziehers), NaN = unbekannt.
    # Nur bei gesetztem Knopf gesammelt; sonst None, kein Speicher, keine
    # Rechenzeit, Block-Inhalt byte-identisch.
    final_margin_l = [] if final_margin_active else None
    # Ast M: M* (geklemmt, Gleichstand +-1, NaN = unbekannt) und m_now, nur mit Knopf.
    margin_eff_final_l = [] if margin_dist_active else None
    margin_now_l = [] if margin_dist_active else None
    # g3 Faktor C: Momente der Suche an der Wurzel, NaN = Feld fehlt im Record.
    root_margin_mean_l = [] if root_margin_active else None
    root_margin_sq_mean_l = [] if root_margin_active else None
    # par.5d: Wertgewicht je Record (0 = Wuerfelphase), nur mit Knopf.
    value_weights_l = [] if value_weights_active else None
    # Task #11 Phase 2: Planes-Puffer NUR im 2D-Modus gesammelt (leere
    # Liste bei encoder="flat" -> keine zusaetzliche Rechenzeit/Speicher
    # im Bestandsverhalten). uint8 (0/1) statt float32, siehe
    # `encoder`-Doku oben -- binaere Kanaele plus die zwei
    # wertetragenden Spezialfeld-Kanaele am Ende.
    planes_l = [] if encoder == "2d" else None

    # TRAEGERAGNOSTISCHER BLOCK (2026-08-31, Nutzer-Auftrag): baut diese
    # Instanz EINEN Datei-Block (`cache_path_override`), dann traegt der
    # Block `pol_w` ohne Traeger-Maske. Die Maske gehoert zum FENSTER und
    # wird beim Zusammenfuegen angewandt -- sonst entwertet jeder
    # Manifest-Wechsel den ganzen Blockbestand, obwohl sich an den Daten
    # nichts aendert. Im Fenster-Modus (kein Override) gilt die Maske
    # unveraendert hier.
    for f in files:
        # `bootstrap_value` ist eine NATIVE [0,1]-Gewinnwahrschein-
        # lichkeit -- das ist seit 2026-08-27 der DEFAULT. Nur die
        # tanh-Aera-Praefixe der Blockliste liefern eine gestauchte
        # Marge, die unten Platt-entstaucht wird (Begruendung der
        # Umkehr an `LEGACY_STRETCHED_PREFIXES` in neural_net.py).
        bootstrap_native = not os.path.basename(f).startswith(LEGACY_STRETCHED_PREFIXES)
        # ZWEITE, unabhaengige Frage: der eingefrorene v20-Traeger-
        # Kurzschluss (siehe `_is_policy_carrier`). Eigene Konstante,
        # damit die Umkehr oben ihn nicht mitdreht.
        v20_wdl_generator = os.path.basename(f).startswith(V20_CARRIER_SHORTCUT_PREFIXES)
        # Policy-Traeger-Regel (siehe pol_w-Kommentar unten und
        # `_is_policy_carrier`-Doku oben): ohne Manifest traegt jede
        # Datei Policy (Bestandsverhalten); mit v20-Manifest (kein
        # `carrier_prefixes`-Feld) nur v20wdl*-Dateien und gelistete
        # Alt-Dateien (Alt-Verhalten, Rueckwaerts-kompatibel); mit
        # v21-Manifest (`carrier_prefixes` gesetzt) nur die
        # gelisteten Dateien plus explizite Praefix-Treffer -- der
        # v20-Kurzschluss greift dann NICHT mehr.
        file_policy_carrier = True if block_mode else _is_policy_carrier(
            os.path.basename(f), policy_carrier_set, carrier_prefixes, v20_wdl_generator)
        with open(f, "rb") as file:
            # corpus_io: erkennt gzip am INHALT (Magic-Bytes), nicht an
            # der Endung -- Bestandsdateien und komprimierte liegen
            # nebeneinander, und der Dateiname bleibt `.pkl`, weil
            # Cache-Schluessel, MOSAIC_DATA_EXCLUDE und alle Globs an
            # ihm haengen.
            game_data = _load_records_fh(file)
            # par.12a: Trajektorien-Bootstrap je Record, ein Vorlauf je
            # Datei (gruppiert nach game_id, Dateireihenfolge).
            # par.19.5 (b15): statt des Werts das Paar (root_q_spaeter, w).
            # par.19.1/19.2 (b11/b12): das lambda-Mittel ueber den Pfad.
            if bootstrap_horizon is None:
                traj_bootstrap = None
            elif bootstrap_traj_conf_scale is not None:
                traj_bootstrap = trajectory_confidence_values(
                    game_data, bootstrap_horizon, bootstrap_traj_conf_scale)
            else:
                traj_bootstrap = trajectory_bootstrap_values(game_data, bootstrap_horizon)
            traj_lambda_bootstrap = (
                None if bootstrap_traj_lambda is None
                else trajectory_lambda_values(game_data, bootstrap_traj_lambda,
                                              opponent=bootstrap_traj_opponent))
            for record_index, step in enumerate(game_data):
                states_l.append(state_to_tensor(step["state"]).numpy())
                if planes_l is not None:
                    planes_l.append(state_to_planes(step["state"]).numpy().astype(np.uint8))
                # λ-Misch-Value-Target-Experiment (siehe ROOT_Q_CACHE_FIELDS-
                # Kommentar oben): root_q ist ein Roh-Feld je Schritt,
                # UNABHAENGIG davon, ob die Partie abgeschlossen ist (anders
                # als val/points_val unten) -- daher hier, VOR dem
                # scores/winner-Zweig, extrahiert. [0,1]-Skala wie rtv,
                # Remap auf [-1,1] beim Cache-Bau (*2.0-1.0). Fehlt bei
                # Ein-Aktion-Zuegen und in Dateien ohne dieses Feld
                # (Commit 2718b9a, v18 aufwaerts) -- dann Maske 0.
                rq = step.get("root_q")
                if rq is not None:
                    root_q_l.append(float(rq) * 2.0 - 1.0)
                    root_q_mask_l.append(1.0)
                else:
                    root_q_l.append(0.0)
                    root_q_mask_l.append(0.0)
                # Schema 19 (RANKING_CACHE_FIELDS, Task #35b): additives
                # `root_child_q`-JSON-Feld -- GLEICHE Reihenfolge/Laenge
                # wie `step["policy"]` (self_play.rs-Vertrag, siehe
                # dortigen root_child_q_field-Kommentar). Braucht
                # mindestens 2 Geschwister, um ueberhaupt ein Paar bilden
                # zu koennen. Die finale `ranking_mask` haengt ZUSAETZLICH
                # von `pol_w` ab (Tiling/Start/`policy_target_valid=False`)
                # -- `pol_w` wird aber erst weiter unten berechnet, daher
                # hier nur die Rohwerte sammeln (`_rk_ids`/`_rk_q`/
                # `_rk_avail`) und den Append ZUSAMMEN mit `polw_l.append`
                # weiter unten nachziehen (gleiche Loop-Iteration,
                # Reihenfolge der Listen bleibt dadurch synchron).
                rcq = step.get("root_child_q")
                _rk_ids = np.full(RANKING_TOPK, -1, dtype=np.int16)
                _rk_q = np.zeros(RANKING_TOPK, dtype=np.float16)
                _rk_avail = 0.0
                if rcq is not None and len(rcq) >= 2:
                    _act_ids = [action_to_id(pe["action"]) for pe in step["policy"]]
                    _pairs = _ranking_topk_pairs(_act_ids, [float(q) for q in rcq], RANKING_TOPK)
                    for _i, (_aid, _q) in enumerate(_pairs):
                        _rk_ids[_i] = _aid
                        _rk_q[_i] = _q
                    _rk_avail = 1.0
                # Audit-F2 (2026-08-05): Rust stempelt `scores`/`winner`
                # auch bei TIMEOUT-ABBRUCH bedingungslos (self_play.rs,
                # dortiger Kommentar verspricht faelschlich einen
                # Downstream-Filter, der nie existierte -- self_play.py
                # WARNT nur). Der -1-Sentinel-Zweig unten war damit auf
                # Rust-Korpora UNERREICHBAR und Abbruch-Zwischenstaende
                # wurden zu harten Sieg-Labels. `game_completed` sperrt
                # unten wdl_outcome (Sentinel -1) und opp_points_mask
                # (0); die weichen val/points-Ziele behalten den
                # Zwischenstand (dokumentierte Restunsicherheit, kein
                # erfundenes HARTES Label). Fehlendes Feld = Alt-Korpus
                # = vertrauenswuerdig; nur explizites False sperrt.
                # Aktueller 900er-Korpus: 0% betroffen (Stichprobe 90
                # Dateien) -- Korrektheits-Fix fuer kuenftige
                # Kampagnen, kein Label-Shift, daher KEIN Schema-Bump.
                game_completed = step.get("completed", True) is not False
                if "scores" in step and "winner" in step:
                    p = step["player"]
                    scores_src = step.get("scores_unclamped", step["scores"])
                    own_total = float(scores_src[p])
                    opp_total = float(scores_src[1 - p])
                    # Weiches, symmetrisches Margin-Ziel statt hartem
                    # ±1 (siehe VALUE_SCHEMA_VERSION=13-Kommentar oben)
                    # -- dieselbe own_total/opp_total-Information wie
                    # bisher, nur nicht mehr an den Raendern
                    # gesaettigt/binarisiert.
                    val = math.tanh((own_total - opp_total) / VALUE_SCALE)
                    # Punktestand-Formel bleibt als separates Aux-Ziel
                    # erhalten (bereits inkl. Wertungsplatten).
                    # Schema 20 (Nutzer 2026-08-10): REIN own, kein
                    # Gegner-Anteil mehr. Der 0,1-Term war nur ueber
                    # `opp_aware_points_utility` rueckgewinnbar, und der
                    # Pfad ist hinter `w == 0.0` toter Code.
                    points_val = math.tanh(own_total / VALUE_SCALE)
                    # Task #28 (PREREG_task28_aggression.md, "Minimal-
                    # invasiver Zuschnitt" Punkt 2): eigenstaendiger
                    # Aux-Ziel-Track fuer den additiven
                    # `opp_points_head` -- spiegelt JEDEN Zweig, der
                    # oben in `points_val` den own-seitigen Term
                    # (tanh(own_total/SCALE) -> own_rtv ->
                    # TD-Blend mit own_bootstrap) bildet, 1:1 auf den
                    # opp-Groessen. NUR durch diese Spiegelung gilt
                    # `points_val == own-Term - EPSILON*opp_points_val`
                    # in JEDEM Zweig (Induktion ueber rtv-/Bootstrap-
                    # Override) -- und damit algebraisch exakt
                    # `own_pts (= own-Term) = points_pred +
                    # VALUE_OPP_EPSILON * opp_pred` bei perfekter
                    # Kopf-Vorhersage. opp_points_val ist ausdruecklich
                    # NICHT `val` gespiegelt (dessen Basis ist die
                    # MARGIN (own-opp)/SCALE, nicht own_total allein).
                    opp_points_val = math.tanh(opp_total / VALUE_SCALE)
                    # Audit-F2: Abbruch-Zwischenstand ist kein echter
                    # Endpunktestand -- Maske 0 (Konvention wie im
                    # Legacy-Zweig unten).
                    opp_points_mask = 1.0 if game_completed else 0.0
                    # Rundenübergangs-Ziel (siehe round_transition.rs/
                    # self_play.rs::play_net_self_play_game): über
                    # mehrere Chance-Node-Samples (verschiedene mögliche
                    # Fabrik-Neubefüllungen) gemittelte NETZ-
                    # Gewinnwahrscheinlichkeit ([0,1], nicht Punkte --
                    # daher NICHT in die own_total/opp_total-Formel
                    # oben eingesetzt, sondern direkt auf den
                    # tanh-Wertebereich [-1,1] reskaliert). Nur
                    # vorhanden, wenn dieser Schritt tatsächlich einen
                    # Rundenübergang erreicht hat (nicht Runde 5, keine
                    # abgebrochenen Partien) -- sonst Fallback auf die
                    # obigen Formeln (hartes ±1 bzw. Punktestand).
                    #
                    # Ab Version 12 ersetzt own_rtv sowohl `val` (das
                    # Hauptziel, das net_mcts.rs tatsächlich für PUCT
                    # liest) als auch `points_val` -- own_rtv ist
                    # bereits exakt auf `val`s Skala (2*win_prob-1),
                    # daher direkt übernommen statt über die
                    # own_total/opp_total-Punkteformel geschickt.
                    rtv = step.get("round_transition_value")
                    # Task #84 (rtv-Ablation Phase 1): Variante kann
                    # den Override komplett ("nortv") oder nur fuer
                    # Runde-1-Zustaende ("nortv_r1") unterdruecken --
                    # Rundenzuordnung identisch zu
                    # offline_diagnosis.py::load_val_samples
                    # (`step["state"]["round"]`).
                    if rtv is not None and value_target_variant == "nortv":
                        rtv = None
                    elif (rtv is not None and value_target_variant == "nortv_r1"
                          and int(step["state"].get("round", 0)) == 1):
                        rtv = None
                    if rtv is not None:
                        own_rtv = float(rtv[p]) * 2.0 - 1.0
                        opp_rtv = float(rtv[1 - p]) * 2.0 - 1.0
                        val = own_rtv
                        points_val = own_rtv  # Schema 20: rein own
                        opp_points_val = opp_rtv  # Task #28: spiegelt own_rtv-Override
                    # Punkt 6 (VALUE_SCHEMA_VERSION=15): TD-Bootstrap-
                    # Blend, siehe Kommentar oben -- mischt HINEIN
                    # (ersetzt `val`/`points_val` nicht komplett wie
                    # `rtv`), da der kurze Horizont eine andere,
                    # naehere Groesse schaetzt als das bisherige Ziel.
                    bv = step.get("bootstrap_value")
                    if bv is not None:
                        own_bootstrap = float(bv[p]) * 2.0 - 1.0
                        opp_bootstrap = float(bv[1 - p]) * 2.0 - 1.0
                        points_bootstrap = own_bootstrap  # Schema 20: rein own
                        val = td_lambda * own_bootstrap + (1.0 - td_lambda) * val
                        points_val = td_lambda * points_bootstrap + (1.0 - td_lambda) * points_val
                        # Task #28: identischer TD-Blend, opp-Seite
                        # (gleiches TD_LAMBDA, gleiche Blend-Formel).
                        opp_points_val = (td_lambda * opp_bootstrap
                                          + (1.0 - td_lambda) * opp_points_val)
                    # Task #34 (VALUE_SCHEMA_VERSION=16, WDL_CACHE_FIELDS):
                    # eigenstaendiges, PARALLELES Ziel -- UNABHAENGIG von
                    # `val`/`rtv` oben (der rtv-Zweig bleibt bewusst
                    # unangetastet, siehe Kopf-Kommentar). Hartes
                    # Sieg/Niederlage-Label plus derselbe TD-Blend-Formel
                    # wie oben, ABER `bv[p]` NICHT auf [-1,1] remappen --
                    # `bootstrap_value` ist bereits eine [0,1]-
                    # Gewinnwahrscheinlichkeit, hier direkt geblendet
                    # (macht den Blend semantisch kohaerent, siehe
                    # STATUS.md "Bonus-Befund").
                    # Audit-F2: nur ECHTE Ausgaenge liefern ein hartes
                    # Label; Abbruch -> Sentinel -1 (wie der Legacy-
                    # Zweig unten) und value_wdl = weiche Projektion
                    # statt eines erfundenen harten Anteils.
                    if game_completed:
                        wdl_outcome_val = 1.0 if int(step["winner"]) == p else 0.0
                        value_wdl = wdl_outcome_val
                        if bv is not None and bootstrap_horizon is not None:
                            # par.12a (Arm v35-b03): QUELLE des
                            # Bootstraps ist die echte Trajektorie --
                            # root_q ([0,1], Record-Raum) des ersten
                            # spaeteren Records derselben Seite
                            # mindestens k Runden spaeter; ohne solchen
                            # Record (Partieende naeher als k Runden)
                            # der Ausgang selbst, dann ist value_wdl =
                            # Ausgang. Gleiche Records wie im Bestand
                            # (`bv is not None`), gleiche λ-Formel;
                            # Entstauchung und Arm K betreffen nur den
                            # gespeicherten Rollout und entfallen hier.
                            _traj_value = traj_bootstrap[record_index]
                            _traj_round = int(step["state"].get("round") or 0)
                            _traj_slot = traj_counts.setdefault(_traj_round, [0, 0, 0])
                            if _traj_value is None:
                                bvp = wdl_outcome_val
                                _traj_slot[1] += 1
                            elif bootstrap_traj_conf_scale is not None:
                                # par.19.5 (b15): w x root_q_spaeter
                                # + (1 - w) x Ausgang, w aus dem
                                # Q-Abstand des spaeteren Records.
                                _later_q, _conf_w = _traj_value
                                bvp = confidence_bootstrap_value(_later_q, _conf_w,
                                                                 wdl_outcome_val)
                                _traj_slot[0] += 1
                            else:
                                bvp = _traj_value
                                _traj_slot[0] += 1
                            if bootstrap_traj_mix is not None:
                                # par.19.3 (b13): mix x (b03-Wert, ohne
                                # Treffer der Ausgang) + (1 - mix) x
                                # Rollout, der Rollout genau wie im
                                # Bestandszweig unten (roh, Blockliste
                                # entstaucht; Arm K ist oben verboten).
                                _rollout = float(bv[p])
                                if not bootstrap_native:
                                    _rollout = _destretch_prob(_rollout)
                                bvp = mixed_bootstrap_value(bvp, _rollout, bootstrap_traj_mix)
                            value_wdl = td_lambda * bvp + (1.0 - td_lambda) * wdl_outcome_val
                        elif bv is not None and bootstrap_traj_lambda is not None:
                            # par.19.1/par.19.2 (b11/b12): lambda-Mittel
                            # der Suchwerte aller spaeteren Stuetzstellen
                            # (b12: beider Seiten, gespiegelt); ohne
                            # Stuetzstelle der Ausgang. Gleiche Records
                            # und gleiche λ-Formel wie im Bestand.
                            _traj_value = traj_lambda_bootstrap[record_index]
                            _traj_slot = traj_counts.setdefault(
                                int(step["state"].get("round") or 0), [0, 0, 0])
                            if _traj_value is None:
                                bvp = wdl_outcome_val
                                _traj_slot[1] += 1
                            else:
                                bvp = _traj_value
                                _traj_slot[0] += 1
                            value_wdl = td_lambda * bvp + (1.0 - td_lambda) * wdl_outcome_val
                        elif bv is not None and bootstrap_margin_scale is not None:
                            # par.14 (Arm v35-b04): QUELLE ist die
                            # realisierte Endmarge des Ziehers,
                            # sigmoid(Marge / b). Hier ist der Ausgang
                            # bekannt (game_completed, scores/winner),
                            # die Marge also endlich. Gleiche Records
                            # und gleiche λ-Formel wie im Bestand.
                            bvp = margin_bootstrap_value(final_margin_of_step(step),
                                                         bootstrap_margin_scale)
                            traj_counts.setdefault(
                                int(step["state"].get("round") or 0), [0, 0, 0])[0] += 1
                            value_wdl = td_lambda * bvp + (1.0 - td_lambda) * wdl_outcome_val
                        elif bv is not None:
                            # Nativ ist der DEFAULT (2026-08-27):
                            # entstaucht wird nur der tanh-Aera-
                            # Bootstrap der Blockliste, alles andere
                            # bleibt roh (siehe
                            # `LEGACY_STRETCHED_PREFIXES`).
                            bvp = float(bv[p])
                            if not bootstrap_native:
                                bvp = _destretch_prob(bvp)
                            # Arm K (par.3b.3, `_bootstrap_coherence_mode`):
                            # die beiden Bootstrap-Wahrscheinlichkeiten
                            # dieses Zustands auf Summe 1 normieren,
                            # BEVOR geblendet wird. Der Gegner-Wert
                            # durchlaeuft dieselbe Entstauchung wie der
                            # eigene -- sonst normierte man zwei Werte
                            # verschiedener Skalen gegeneinander.
                            if bootstrap_coherence == "sum1":
                                bvo = float(bv[1 - p])
                                if not bootstrap_native:
                                    bvo = _destretch_prob(bvo)
                                _bsum = bvp + bvo
                                # Summe 0 kann nur aus zwei exakten
                                # Nullen kommen -- dann gibt es nichts
                                # zu normieren, Rohwert bleibt stehen.
                                if _bsum > 0.0:
                                    bvp = bvp / _bsum
                            value_wdl = td_lambda * bvp + (1.0 - td_lambda) * wdl_outcome_val
                        elif traj_counts is not None:
                            # Zaehlung: Record ohne bootstrap_value,
                            # im Bestand wie im Arm unveraendert der
                            # Ausgang ohne Blend.
                            _traj_round = int(step["state"].get("round") or 0)
                            traj_counts.setdefault(_traj_round, [0, 0, 0])[2] += 1
                        value_wdl = min(1.0, max(0.0, value_wdl))
                    else:
                        wdl_outcome_val = -1.0
                        value_wdl = min(1.0, max(0.0, (val + 1.0) * 0.5))
                else:
                    val = float(step["value"])
                    points_val = val
                    # Task #28: unvollstaendige Partie (kein scores/
                    # winner) -- gleicher Fallback-PFAD wie points_val
                    # (`points_val = val`), aber hier Maske 0 statt
                    # eines erfundenen Werts (PREREG-Vorgabe: "Maske 0
                    # statt eines erfundenen Werts").
                    opp_points_val = 0.0
                    opp_points_mask = 0.0
                    # Task #34: kein echtes Sieg/Niederlage-Label
                    # vorhanden -- grobe Projektion der alten
                    # tanh-Marge auf [0,1] als bestmoegliche Naeherung
                    # (kein erfundenes hartes Label), `wdl_outcome`
                    # bekommt den "unbekannt"-Sentinel -1.0 (analog zur
                    # Ownership-Konvention).
                    value_wdl = (val + 1.0) * 0.5
                    wdl_outcome_val = -1.0
                values_l.append([val])
                points_l.append([points_val])
                opp_points_l.append([opp_points_val])
                opp_points_mask_l.append(opp_points_mask)
                value_wdl_l.append([value_wdl])
                wdl_outcome_l.append([wdl_outcome_val])
                # E2-Arm: Endmarge nur aus ECHTEN Ausgaengen, sonst NaN
                # (`final_margin_of_step`, dieselbe Bedingung wie
                # `wdl_outcome_val` oben). Gleichstand (Marge 0)
                # entscheidet beim Verlust `wdl_outcome` (`winner`).
                if final_margin_l is not None:
                    final_margin_l.append(final_margin_of_step(step))
                # Ast M: dieselbe Iteration, Listen bleiben synchron.
                if margin_eff_final_l is not None:
                    margin_eff_final_l.append(effective_margin_of_step(step))
                    margin_now_l.append(margin_now_of_step(step))
                # g3 Faktor C: beide Felder nur ZUSAMMEN (die Suche schreibt sie als Paar,
                # `set_root_margin_fields`); ein einzelnes gilt als fehlend.
                if root_margin_mean_l is not None:
                    _rm1 = step.get("root_margin_mean")
                    _rm2 = step.get("root_margin_sq_mean")
                    if _rm1 is None or _rm2 is None:
                        root_margin_mean_l.append(float("nan"))
                        root_margin_sq_mean_l.append(float("nan"))
                    else:
                        root_margin_mean_l.append(float(_rm1))
                        root_margin_sq_mean_l.append(float(_rm2))
                # par.5d: Wertgewicht in derselben Iteration wie die
                # Wertziele darueber (Listen bleiben synchron).
                if value_weights_l is not None:
                    value_weights_l.append(dice_phase_value_weight(step))

                t_policy = np.zeros(NUM_ACTIONS, dtype=np.float32)
                for pe in step["policy"]:
                    t_policy[action_to_id(pe["action"])] += pe["prob"]
                s = t_policy.sum()
                if s > 0: t_policy /= s
                if POLICY_TARGET_SHARPEN_EXPONENT != 1.0:
                    t_policy = np.power(t_policy, POLICY_TARGET_SHARPEN_EXPONENT, dtype=np.float32)
                    s2 = t_policy.sum()
                    if s2 > 0: t_policy /= s2
                policies_l.append(t_policy)

                mask = np.zeros(NUM_ACTIONS, dtype=np.float32)
                moves = step.get("valid_actions") or step["state"].get("valid_moves", [])
                for move in moves:
                    mask[action_to_id(move)] = 1.0
                # Selbstkonsistenz: die tatsächlich gespielten Policy-Aktionen
                # sind per Definition legal – immer in die Maske aufnehmen.
                # Verhindert Policy-Leaks (Target-Masse auf maskierter Aktion →
                # explodierender Policy-Loss), falls valid_actions unvollständig ist.
                pol_ids = [action_to_id(pe["action"]) for pe in step["policy"]]
                for i in pol_ids:
                    mask[i] = 1.0
                # Klasse W par.3c: Platzwahl-Record -> Maske nur ueber
                # `dice_place_ids` (ohne Feld unveraendert).
                mask = restrict_mask_to_dice_place_ids(mask, step, pol_ids)
                # S1 des Netz-Tilings (PREREG_entity_net_tiling.md par.4i-b Punkt 3,
                # Knopf MOSAIC_TILING_CELL_POLICY): auf einem S0-Platzierungsschritt
                # ERSETZEN Zell-One-hot und Zell-Maske das alte Ziel (274..327, plus
                # Chips/Ende in der Maske); `pol_w` wird unten 1. Ohne Knopf None
                # fuer jeden Record, Ziel und Maske unveraendert.
                # S2 (par.4i): `chooser == "s2"` liefert unter demselben Knopf die
                # volle completed-Q-Verteilung ueber die Zell-IDs
                # (`tiling_cell_policy_distribution`); geschaerft wie jedes andere
                # Policy-Ziel oben (POLICY_TARGET_SHARPEN_EXPONENT, beim One-hot
                # wirkungslos).
                _cell_target = tiling_cell_policy_distribution(step) if tiling_cell_policy else None
                if _cell_target is not None:
                    _cell_probs, _cell_legal = _cell_target
                    t_policy = np.zeros(NUM_ACTIONS, dtype=np.float32)
                    for _cid, _p in _cell_probs.items():
                        t_policy[_cid] = _p
                    if POLICY_TARGET_SHARPEN_EXPONENT != 1.0:
                        t_policy = np.power(t_policy, POLICY_TARGET_SHARPEN_EXPONENT, dtype=np.float32)
                    _cs = t_policy.sum()
                    if _cs > 0:
                        t_policy /= _cs
                    policies_l[-1] = t_policy
                    mask = np.zeros(NUM_ACTIONS, dtype=np.float32)
                    mask[_cell_legal] = 1.0
                # S3 (par.4i-h-7, Knopf MOSAIC_CHIP_POLICY): Chip-/Aufhoer-Ziel in place.
                # Mit zusaetzlich MOSAIC_CHIP_STAGE_FEATURES: bedingtes Ziel (Wurzel = Reihe) plus
                # Teilschritt-Zeilen am Iterationsende (`chip_stage_target.py`), sonst der Beutel.
                _chip_tgt = chip_conditional_target(step) if chip_policy and chip_stage_target_enabled() else None
                if _chip_tgt is not None:
                    chip_stage_apply_root(_chip_tgt, policies_l[-1], mask)
                _chip_hit = _chip_tgt is not None or (chip_policy and chip_policy_apply(step, policies_l[-1], mask))
                masks_l.append(mask)

                moon_target = np.full(5, -1.0, dtype=np.float32)
                # par.12.1 Arm b04: bei `played` kommt die Reihenfolge aus
                # der Suchverteilung statt aus dem No-Op-Label (par.12.0).
                if moon_target_source == "played":
                    moon_order = moon_target_from_policy(step)
                else:
                    moon_order = step.get("moon_order_target", None)
                if moon_order:
                    for rank, color_name in enumerate(moon_order):
                        c_idx = _CIDX.get(color_name, -1)
                        if c_idx >= 0:
                            moon_target[c_idx] = float(rank)
                moon_l.append(moon_target)

                # Policy-Loss nur für ECHTE Drafting-Schritte: Tiling/Start-
                # Steps sind one-hot Solver-/Heuristik-Züge, die das Netz nie
                # vorhersagen muss (Tiling macht der DFS-Solver). Sie fluten
                # sonst den Policy-Head mit Tiling-Aktionen → das Netz legt
                # auch in der Drafting-Phase Masse auf (illegale) Tiling-IDs
                # und die Drafting-Priors verkommen zu Rauschen.
                phase = step["state"].get("phase")
                is_start = any(pe["action"].get("is_start") for pe in step["policy"])
                # PREREG_start_dome_choice.md par.9c (2026-09-12): ein
                # Start-Record, dessen Setzung die SUCHE getroffen hat,
                # traegt ein echtes Besuchsziel -- kein One-Hot auf eine
                # Handregel und keine Zufallswahl. Genau diese Records
                # (`start_by_search: true`) bekommen Policy-Gewicht 1;
                # ALLE uebrigen Start-Records bleiben bei 0, inklusive
                # der gestreuten (par.9b, `policy_target_valid=false`)
                # -- die Bedingung fragt beide Felder ab, nicht nur das
                # neue. Das Feld existiert in keinem Korpus vor dem
                # 2026-09-12; dort ist die Zeile wirkungslos und der
                # Datensatz byte-identisch (`.get` liefert None).
                #
                # `phase`: der Start-Record wird VOR dem Anwenden
                # geschnitten, seine Phase ist damit "drafting" ODER
                # "start_placement", je nach Serialisierung -- deshalb
                # steht die Ausnahme NEBEN der Phasenbedingung und nicht
                # in ihr (geprueft an self_play.rs::start_placement_step:
                # `state_to_json` laeuft vor `apply_start_placement`).
                start_by_search = (
                    bool(step.get("start_by_search"))
                    and step.get("policy_target_valid") is not False
                )
                pol_w = (
                    1.0
                    if (phase == "drafting" and not is_start) or start_by_search
                    else 0.0
                )
                # S1 des Netz-Tilings: der S0-Platzierungsschritt (und der
                # S2-Record) traegt jetzt ein Zell-Ziel (oben, `_cell_target`),
                # also Policy-Gewicht 1. Die
                # Nullsetzungen darunter (Traeger-Manifest, PCR, ...) gelten weiter.
                if _cell_target is not None or _chip_hit:
                    pol_w = 1.0
                # Schema 17 / v20-Zwei-Klassen-Fenster: liegt ein
                # Policy-Traeger-Manifest vor, tragen ALT-Dateien nur
                # dann Policy-Ziele, wenn sie darin gelistet sind --
                # alle uebrigen Alt-Dateien sind reines Value-Material
                # (Nutzer-Design 2026-08-06: 1350 v18- + 450
                # v17-Partien Policy-aktiv). v20wdl*-Dateien regeln
                # sich selbst ueber `policy_target_valid` (Schwarm).
                if not file_policy_carrier:
                    pol_w = 0.0
                # Umbau 2026-08-31: im DATEI-BLOCK-Modus wird nicht
                # maskiert -- `file_policy_carrier` ist dort per
                # Konstruktion True (siehe Bindung oben), die Maske
                # kommt erst beim Zusammenfuegen des Fensters
                # (build_cache_parallel.merge). Der Block bleibt damit
                # traegeragnostisch und ueberlebt jeden
                # Manifest-Wechsel.
                # PCR (Task #14): Cheap-Suche-Zuege tragen ein explizites
                # `policy_target_valid=false` (self_play.rs, Feld nur bei
                # aktivem PCR vorhanden) -- ihr Visit-Ziel stammt aus einer
                # verkuerzten Suche und ist als Policy-Ziel unzuverlaessig
                # (PREREG_pcr.md). Maske 0 wie Tiling/Start-Schritte; das
                # Value-/Punkte-/root_q-Ziel bleibt unmaskiert. Feld fehlt
                # (None) in allen Nicht-PCR-Korpora -> dort byte-identisch.
                # MOSAIC_IGNORE_POLICY_TARGET_VALID (2026-08-25,
                # PREREG_v22_window.md par.4): setzt genau DIESE
                # Maskierung aus -- der Traeger-A/B-Arm. Im v22-Korpus
                # tragen 61,8 Prozent der Draftingzuege die Flagge, weil
                # sie Vorzugszuege des v2-Lehrers sind; ob der
                # Policy-Kopf sie sehen soll, ist die offene Frage. Die
                # ANDEREN Nullsetzungen (Tiling/Start, Traeger-Manifest,
                # PCR) bleiben unberuehrt -- sonst waere es ein anderer
                # Arm als der registrierte. Default aus =
                # bestandsidentisch; der Schalter steht im Cache-Key,
                # sonst zoege der zweite Lauf still den ersten Cache.
                if step.get("policy_target_valid") is False and not _IGNORE_PTV:
                    pol_w = 0.0
                # Rueckgabe-Streuung (2026-09-19, PREREG_dome_return_order.md
                # 12.12 Schritt 3): ein Record, dessen Rueckgabe-Reihenfolge
                # GESTREUT wurde, traegt `return_order_randomized: true`
                # (self_play.rs). Seine gespielte Aktion ist Zufall, kein
                # Entscheid -- als Policy-Ziel waere sie Rauschen.
                #
                # EIGENE Bedingung, NICHT ueber `policy_target_valid`: beide
                # Ketten fahren MOSAIC_IGNORE_POLICY_TARGET_VALID=1, dort
                # waere die Maske wirkungslos (genau die Falle aus 12.12).
                # Vorbild ist die gestreute Startkuppel oben, die ebenfalls an
                # einer eigenen Bedingung haengt und den Schalter nicht
                # durchlaesst.
                #
                # Das VALUE-Ziel bleibt unberuehrt -- der gestreute Zustand ist
                # genau das, was der Value-Kopf sehen soll (par.11c: "ich will
                # ja nur dass das netz sieht das kuppelplatten auch einfach so
                # aus dem stapel gezogen werden koennen").
                #
                # Feld fehlt in JEDEM Korpus vor dem 2026-09-19 -> `.get`
                # liefert None, die Zeile ist dort wirkungslos und der
                # Datensatz byte-identisch.
                if step.get("return_order_randomized") is True:
                    pol_w = 0.0
                # Code-Review 2026-09-26 #16: faellt die Netz-Suche auf
                # einen ZUFALLSZUG zurueck, schreibt self_play.rs die
                # Record-Flagge `fallback_random_action: true`
                # (self_play.rs fallback_random_action_field, NUR wenn
                # der Rueckfall feuerte). Das Policy-Ziel eines solchen
                # Records waere ein One-hot auf Zufall. Eigene Bedingung
                # OHNE `_IGNORE_PTV`-Ausnahme, aus demselben Grund wie die
                # Zeile darueber: die Ketten fahren
                # MOSAIC_IGNORE_POLICY_TARGET_VALID=1.
                #
                # KEINE Cache-Schluessel-Komponente, Begruendung wie bei
                # der Rueckgabe-Maske (window_cache_key, Kommentar
                # 2026-09-19): die Maske ist kein Knopf, sondern gilt
                # immer, sobald das Feld im Record steht; ein
                # unbedingter Suffix entwertete jeden vorhandenen Cache.
                # Kollision ausgeschlossen, weil das Feld erst mit dem
                # Wheel aus f27f8ff6 (2026-09-27) existiert und noch kein
                # Korpus damit erzeugt wurde: das juengste Lauf-Manifest
                # (manifest_v32-b01-value-wegc_20260926_200223, Commit
                # 1e4504c2) traegt keinen Schluessel `tie_mirror_p`, lief
                # also auf dem Wheel davor (geprueft 2026-09-27). Ohne
                # Feld liefert `.get` None -> Datensatz byte-identisch.
                if step.get("fallback_random_action") is True:
                    pol_w = 0.0
                # K2-Korpuskorrektur (PREREG_entity_search_generations.md
                # par.3/par.6, 2026-11-30): ein Alt-Record mitten im
                # Stapelzug wird in "vor dem Aufhoeren" und "nach dem
                # Aufhoeren" geteilt. Das Policy-Ziel des ersten Teils
                # (Peek gegen Stop) stammt aus einer Suche, die die
                # Vorderseiten schon kannte, und ist darum kein Ziel.
                # Eigene Bedingung OHNE `_IGNORE_PTV`-Ausnahme, gleiche
                # Begruendung wie die zwei Zeilen darueber; Wertziel
                # bleibt. Feld fehlt in jedem unkorrigierten Korpus ->
                # byte-identisch; korrigierte Dateien tragen einen
                # eigenen Namen und damit eigene Schluessel.
                if step.get("policy_from_revealed_fronts") is True:
                    pol_w = 0.0
                # Klasse W (PREREG_asymmetric_selfplay.md par.3/par.3a):
                # optionale `dice_trigger`-Maske, hinter dem Knopf in BEIDEN
                # Cache-Schluesseln. Ohne Knopf wirkungslos.
                if asymmetric_policy_masked(step, mask_dice_trigger):
                    pol_w = 0.0
                polw_l.append(np.float32(pol_w))
                # Schema 19 (RANKING_CACHE_FIELDS): finale Maske erst
                # HIER moeglich -- `pol_w` (inkl. aller obigen
                # Sonderfaelle: Tiling/Start, Policy-Traeger-Manifest,
                # PCR) ist jetzt final berechnet. `_rk_avail` kam aus
                # dem `root_child_q`-Block oben (gleiche Loop-Iteration).
                ranking_ids_l.append(_rk_ids)
                ranking_q_l.append(_rk_q)
                ranking_mask_l.append(np.float32(_rk_avail if pol_w > 0.0 else 0.0))
                rounds_l.append(np.int8(step["state"].get("round", 0)))
                if _chip_tgt is not None:  # S3: Teilschritt-Zeilen, kopieren die Wurzel-Zeile (par.4i-h-7)
                    chip_stage_append_rows(_chip_tgt, dict(
                        states=states_l, policies=policies_l, masks=masks_l, polw=polw_l, moon=moon_l,
                        values=values_l, points=points_l, rounds=rounds_l, planes=planes_l,
                        opp_points=opp_points_l, opp_points_mask=opp_points_mask_l,
                        root_q=root_q_l, root_q_mask=root_q_mask_l, value_wdl=value_wdl_l,
                        wdl_outcome=wdl_outcome_l, ranking_ids=ranking_ids_l, ranking_q=ranking_q_l,
                        ranking_mask=ranking_mask_l, final_margin=final_margin_l,
                        margin_eff_final=margin_eff_final_l, margin_now=margin_now_l,
                        root_margin_mean=root_margin_mean_l, root_margin_sq_mean=root_margin_sq_mean_l,
                        value_weights=value_weights_l), step["state"])

    # par.12a: Zusammenfassung der Bootstrap-Quellen je Bauaufruf (ueber
    # alle Dateien dieses Baus). Im Block-Modus (eine Datei je Bau)
    # bleibt es beim Attribut: `tools/build_cache_incremental.py`
    # summiert die Bloecke und druckt EINE Zusammenfassung je Lauf,
    # statt je Datei sechs Zeilen in den Fortschritt zu streuen.
    if traj_counts is not None and not block_mode:
        _lines = (format_margin_counts(traj_counts, bootstrap_margin_scale_str)
                  if bootstrap_margin_scale is not None
                  else format_trajectory_counts(traj_counts, bootstrap_horizon,
                                                label=", ".join(
                                                    f"{k}={v}" for k, v in _bv_cfg.items()
                                                    if k not in ("source", "horizon", "margin_scale")
                                                    and v not in (None, False)) or None))
        for _line in _lines:
            print(_line, flush=True)

    # RAM-Fix (2026-07-31): jede *_l-Liste wird SOFORT nach ihrer
    # *_np-Konvertierung freigegeben (statt alle Listen bis nach der
    # letzten Konvertierung inkl. `planes_np` mitzuschleppen) -- senkt
    # die Transientspitze waehrend des Cache-Baus, an der Liste UND
    # fertiges Array je Feld kurzzeitig gleichzeitig im Speicher
    # standen. Bei ~1,3 Mio. Zuegen (voller Korpus) sind `states_l`/
    # `policies_l`/`masks_l`/`planes_l` allein je mehrere GB (Python-
    # Objekt-Overhead pro Listenelement kommt oben drauf) -- ein
    # realer from-scratch-2D-Lauf auf dem vollen Korpus ist mit der
    # alten Reihenfolge (ein Sammel-`del` ganz am Ende) vermutlich an
    # genau dieser Spitze bzw. der anschliessenden Dauerlast
    # gestorben (spurlos, kein Traceback, siehe `_open_planes_h5`).
    # RAM-Optimierung v20 (2026-08-06, Nutzer-Auftrag): das
    # 21k-Partien-Fenster (~3,4 Mio Zustaende) wuerde in float32
    # ~35-40 GB RSS kosten (gemessen: 12,1 KB/Zustand bei 9k Partien,
    # 32 GB Maschine). Kompakte Typen druecken das auf ~6 KB/Zustand:
    # - states/policies -> float16 (Eingaben/Soft-Targets; Quantisierung
    #   ~6e-4 relativ, weit unter Seed-Rauschen; NICHT bit-identisch,
    #   Notausstieg MOSAIC_CACHE_F32=1),
    # - masks -> uint8 (0/1, EXAKT),
    # - planes waren bereits uint8.
    # train.py castet je Batch nach dem Device-Move auf float32.
    _f = np.float32 if _cache_f32_active() else np.float16
    states_np    = np.array(states_l,    dtype=_f);         del states_l
    policies_np  = np.array(policies_l,  dtype=_f);         del policies_l
    values_np    = np.array(values_l,    dtype=np.float32); del values_l
    masks_np     = np.array(masks_l,     dtype=np.uint8);   del masks_l
    moon_np      = np.array(moon_l,      dtype=np.float32); del moon_l
    polw_np      = np.array(polw_l,      dtype=np.float32); del polw_l
    points_np    = np.array(points_l,    dtype=np.float32); del points_l
    rounds_np    = np.array(rounds_l,    dtype=np.int8);    del rounds_l
    root_q_np      = np.array(root_q_l,      dtype=np.float32); del root_q_l
    root_q_mask_np = np.array(root_q_mask_l, dtype=np.float32); del root_q_mask_l
    opp_points_np      = np.array(opp_points_l,      dtype=np.float32); del opp_points_l
    opp_points_mask_np = np.array(opp_points_mask_l, dtype=np.float32); del opp_points_mask_l
    value_wdl_np    = np.array(value_wdl_l,    dtype=np.float32); del value_wdl_l
    wdl_outcome_np  = np.array(wdl_outcome_l,  dtype=np.float32); del wdl_outcome_l
    ranking_ids_np  = np.array(ranking_ids_l,  dtype=np.int16);   del ranking_ids_l
    ranking_q_np    = np.array(ranking_q_l,    dtype=np.float16); del ranking_q_l
    ranking_mask_np = np.array(ranking_mask_l, dtype=np.float32); del ranking_mask_l
    # E2-Arm: 1-D float32 (ganze Punktzahlen, exakt darstellbar), NaN = unbekannt.
    final_margin_np = None
    if final_margin_l is not None:
        final_margin_np = np.array(final_margin_l, dtype=np.float32); del final_margin_l
    # Ast M: 1-D float32, ganze Punkte (exakt darstellbar), M* NaN = unbekannt.
    margin_eff_final_np = margin_now_np = None
    if margin_eff_final_l is not None:
        margin_eff_final_np = np.array(margin_eff_final_l, dtype=np.float32); del margin_eff_final_l
        margin_now_np = np.array(margin_now_l, dtype=np.float32); del margin_now_l
    root_margin_mean_np = root_margin_sq_mean_np = None
    if root_margin_mean_l is not None:
        root_margin_mean_np = np.array(root_margin_mean_l, dtype=np.float64)
        del root_margin_mean_l
        root_margin_sq_mean_np = np.array(root_margin_sq_mean_l, dtype=np.float64)
        del root_margin_sq_mean_l
    value_weights_np = None
    if value_weights_l is not None:
        value_weights_np = np.array(value_weights_l, dtype=np.float32); del value_weights_l
    planes_np    = None
    if planes_l is not None:
        planes_np = np.array(planes_l, dtype=np.uint8)
        del planes_l

    arrays = {
        "states": states_np, "policies": policies_np, "values": values_np,
        "masks": masks_np, "moon_order_targets": moon_np, "policy_weights": polw_np,
        "points_forecast": points_np, "rounds": rounds_np,
        "root_q": root_q_np, "root_q_mask": root_q_mask_np,
        "opp_points_forecast": opp_points_np, "opp_points_mask": opp_points_mask_np,
        "values_wdl": value_wdl_np, "wdl_outcome": wdl_outcome_np,
        "ranking_action_ids": ranking_ids_np, "ranking_child_q": ranking_q_np,
        "ranking_mask": ranking_mask_np,
        "final_margin": final_margin_np,
        "margin_eff_final": margin_eff_final_np, "margin_now": margin_now_np,
        "root_margin_mean": root_margin_mean_np, "root_margin_sq_mean": root_margin_sq_mean_np,
        "value_weights": value_weights_np, "planes": planes_np,
    }
    return arrays, traj_counts


def pack_storage_arrays(arrays, cache_nopack):
    """Bitpacking (RAM-Optimierung v21, PREREG_v21_window.md "RAM-Voraussetzung"):
    `masks` ist striktes 0/1 (`_pack_bits`), `planes` nur in seinem binaeren
    Vorderteil (`_pack_planes`) -- verlustfrei in beiden Faellen (masks 406->51 B,
    planes 2844->419 B je Sample, exaktes Layout siehe `_pack_bits`-Kopf-Kommentar
    in corpus_dataset.py). `cache_nopack` (bereits Teil des Cache-Keys) erzwingt
    als Notausstieg das alte unkomprimierte Format 1:1. `arrays["masks"]`/
    `arrays["planes"]` werden durch die (ggf. gepackte) Speicherform ERSETZT, alles
    danach (HDF5-Schreiben, `self.masks`) bleibt dadurch unabhaengig vom Packmodus.
    Rueckgabe: `bitpacked` (bool)."""
    bitpacked = not cache_nopack
    if bitpacked:
        arrays["masks"] = _pack_bits(arrays["masks"])  # [N,406] -> [N,51]
        if arrays["planes"] is not None:
            # `_pack_planes`, NICHT `_pack_bits`: der Block ist seit den
            # zwei Spezialfeld-Kanaelen nicht mehr durchweg binaer.
            arrays["planes"] = _pack_planes(arrays["planes"])  # [N,79,6,6] -> [N,419]
    return bitpacked
