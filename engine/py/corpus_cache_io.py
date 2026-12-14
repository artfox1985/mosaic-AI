# -*- coding: utf-8 -*-
"""HDF5-Fenster-Cache des Korpus: Pfad, Lesen, Schreiben.

Herausgeloest aus `MosaicDataset.__init__` (corpus_dataset.py). Der Konstruktor
ist seither nur noch Ablaufsteuerung; Cache-Schluessel (`window_cache_key`,
`WindowCacheKey`, `verify_cache_file`, `stamp_cache_key_attrs`) bleiben in
`corpus_dataset.py`, hier liegt, was mit der Datei selbst passiert. Verhalten
unveraendert: gleiche Datasets in gleicher Reihenfolge, gleiche dtypes, gleiche
Kompression, gleiche Attribute.

Was hier liegt:
- `init_field_slots`: die Attribut-Vorbelegung des Datensatzes (Felder, die nur
  bei aktivem Knopf oder durch eine spaetere Methode gesetzt werden).
- `resolve_cache_path`: Cache-Pfad inkl. `cache_path_override`, `--cache-file`
  und Namenspfad-Waechter.
- `load_window_cache` / `write_window_cache` / `attach_built_arrays`.

NEUE KORPUS-ARME gehoeren NICHT als Zweig in `MosaicDataset.__init__`, sondern
in einen eigenen Baustein (CLAUDE.md, "Ausfuehrungsdateien wachsen nicht mit
jedem Arm"); ein neues Cache-Feld ist hier ein Eintrag in `_OPTIONAL_GROUPS`
(Schreiben, Anhaengen) plus sein Lese-Block in `_load_knob_fields`.

Abhaengigkeit: dieses Modul greift auf `corpus_dataset` ZUR AUFRUFZEIT zu
(`_cd.<Name>`), damit ein Patch auf einen Namen dort wirkt wie vor dem Auszug;
`corpus_dataset` importiert dieses Modul erst im Konstruktor, daher kein
Importzyklus.
"""

import os

import torch

import corpus_dataset as _cd
from config import NUM_ACTIONS
from neural_net import NUM_PLANES_CHANNELS, RANKING_TOPK
from sparse_policies import compact_policies  # duenne Policy-Ziele im RAM


def init_field_slots(ds):
    """Belegt die Felder vor, die nur bei aktivem Knopf (oder durch eine spaetere
    Methode) einen Wert bekommen; `None` = Feld nicht aktiv, die Tupel-Form von
    `__getitem__`/`get_batch` bleibt dann die bisherige. Reihenfolge der
    Zuweisungen wie im frueheren Konstruktor."""
    # Planes-Ladeverhalten (Task #11 Phase 2, Historie 2026-07-31):
    # STANDARD ist seit 2026-07-31 wieder komplett ins RAM (`_planes_eager_tensor`,
    # siehe `_maybe_load_planes_eager`) -- ein 30s-Vergleichsmesswert auf dem
    # echten 1,3-Mio-Sample-Cache zeigte lazy Pro-Index-h5py-Zugriffe als
    # ~400.000x langsamer (205ms/Sample vs. 0,5µs/Sample), was drei
    # vermeintliche "stille Abstuerze" beim ersten from-scratch-2D-Sweep
    # tatsaechlich erklaert (kein Crash, sondern ein Prozess, der bei
    # Batch=256 ~52s/Batch fuer reine Planes-I/O gebraucht haette und beim
    # Task-Management beendet wurde) -- KEIN Speicherproblem: die Maschine
    # hat 34,3 GB RAM, ein Planes-Split braucht ~3,6 GB. `MOSAIC_PLANES_LAZY=1`
    # schaltet den lazy Pro-Index-HDF5-Zugriff optional wieder ein --
    # NUR fuer echt knappe RAM-Verhaeltnisse gedacht (siehe
    # `_maybe_load_planes_eager`-Docstring fuer die Kosten-Abwaegung).
    ds._planes_h5_path = None
    ds._planes_h5_file = None
    ds._planes_eager_tensor = None
    ds._planes_dataset_name = None  # 'planes' oder 'planes_packed' (RAM-Optimierung v21)
    ds.bitpacked = False  # True, sobald masks/planes gepackt geladen/gebaut werden (unten)
    # E2-Arm (`file_cache_key._final_margin_key`): rohe Endmarge je Zustand,
    # NaN = unbekannt. None = Feld nicht aktiv; dann bleibt die Tupel-FORM
    # von `__getitem__`/`get_batch` exakt die bisherige.
    ds.final_margin = None
    # Ast M (`file_cache_key._margin_dist_key`): effektive Endmargin M* und
    # verbuchte Margin m_now je Zustand. None = nicht aktiv; Tupel-Form dann
    # unveraendert (Muster `final_margin`).
    ds.margin_eff_final = None
    ds.margin_now = None
    # g3 Faktor C (`file_cache_key._root_margin_moments_key`): Momente der Margin-Verteilung
    # der Suche an der Wurzel je Zustand [N] float64, NaN = Record ohne Feld. None = nicht
    # aktiv. Gehen NICHT ins Batch-Tupel (Tupel-Form unveraendert); train.py liest sie ueber
    # `search_margin_form.attach_search_form`.
    ds.root_margin_mean = None
    ds.root_margin_sq_mean = None
    # M1b (PREREG_entity_value_target.md par.4j): (lambda, p_root) je Zeile [N, 2],
    # gesetzt NUR durch `prepare_margin_side_mix`; None = Tupel-Form unveraendert.
    ds.margin_side_mix = None
    # M1c (PREREG_entity_value_target.md par.4j): rekonstruierter Partieindex und die
    # 0/1-Maske des Margin-Wertverlusts der laufenden Epoche [N]; gesetzt NUR durch
    # `set_value_subsample_epoch`; None = Tupel-Form unveraendert.
    ds.game_index = None
    ds.value_subsample_w = None
    # g2-b49 (PREREG_entity_shared_base_towers.md par.5d): Verweis je Zeile [N, 3] int64 =
    # (Zeile der Lehrer-Tabelle oder -1, Verschiebung in ganzen Bereichen, Vorzeichen +-1 fuer
    # den Spielerwechsel am Folgezustand), gesetzt NUR durch
    # `margin_form_teacher.attach_teacher_form` (train.py --margin-form-teacher); None =
    # Tupel-Form unveraendert.
    ds.margin_form_teacher_ref = None
    # par.5d: Wertmaske der Wuerfelphase. None = Feld nicht aktiv; dann
    # bleiben Tupel-Form und Block-Inhalt exakt die bisherigen (Muster
    # `final_margin`).
    ds.value_weights = None
    # par.12a: Zaehlung der Bootstrap-Quellen je Runde ({runde: [spaeterer
    # Record, Ausgang, ohne bootstrap_value]}); nur gesetzt, wenn dieser
    # Aufruf mit MOSAIC_BOOTSTRAP_SOURCE=trajectory tatsaechlich BAUT.
    ds.trajectory_bootstrap_counts = None


def resolve_cache_path(data_dir, cache_key, wk, files, *, cache_path_override, cache_file):
    """Ermittelt den Cache-Pfad; Rueckgabe `(cache_path_h5, cache_file_info)`.

    Vorrang: `cache_file` (vorab gebauter, geprueft ausgewiesener Fenster-Cache)
    vor `cache_path_override` (Datei-Block-Namensraum) vor dem errechneten
    `data/.cache_<key>.h5`. `cache_file_info` ist nur unter `--cache-file`
    gesetzt (Selbstauskunft fuer das Trainings-Manifest), sonst None."""
    cache_path_h5 = os.path.join(data_dir, f".cache_{cache_key}.h5")
    # `cache_path_override` (Hebel 4, PREREG_cache_build_time.md par.6):
    # der Datei-Cache braucht einen EIGENEN Schluessel-Namensraum
    # (`per_file_cache_key`), nicht den Fenster-Schluessel oben. Statt die
    # Schluesselbildung hier zu verzweigen -- was den Fenster-Schluessel
    # anfassbar machen wuerde und damit jeden Bestands-Cache gefaehrdet --
    # nimmt der Aufrufer den fertigen Pfad mit. Default None = die Zeilen
    # darueber gelten unveraendert, Bestandsverhalten bit-identisch.
    if cache_path_override is not None:
        cache_path_h5 = cache_path_override
    # `cache_file` (Schlachtplan A0 Schritt 2c, 2026-08-28): ein VORAB
    # gebauter Fenster-Cache (tools/build_cache_parallel.py) wird direkt
    # benutzt, statt ihn hier seriell nachzubauen (~2,6 h auf dem vollen
    # Korpus). Der Unterschied zu `cache_path_override` ist der Waechter:
    # `cache_path_override` sagt "nimm diesen Pfad, ich weiss was ich tue"
    # (Datei-Block-Namensraum, Aufrufer haelt den Schluessel selbst), hier
    # dagegen kommt die Datei von aussen und MUSS sich ausweisen. Deshalb
    # schliessen sich beide aus.
    cache_file_info = None
    if cache_file is not None:
        if cache_path_override is not None:
            raise ValueError(
                "cache_file und cache_path_override schliessen sich aus: der eine "
                "prueft den Fenster-Schluessel, der andere umgeht ihn bewusst.")
        cache_file_info = _cd.verify_cache_file(cache_file, wk)
        cache_path_h5 = cache_file
        print(f"📦 --cache-file: '{cache_file}' -- Schluessel {wk.key} bestaetigt "
              f"({len(files)} Dateien, {cache_file_info['rows']} Zustaende). "
              f"Kein Cache-Bau.", flush=True)

    # NAMENSPFAD-WAECHTER (2026-09-16): wird der Cache ueber den ERRECHNETEN
    # Schluessel gefunden (`data/.cache_<key>.h5`, Zeile oben), prueft bis
    # heute niemand, ob die Datei diesen Schluessel auch TRAEGT -- der Name
    # war das einzige Argument. Er luegt aber nachweislich:
    # `.cache_35c6bd2b9bd2.h5` traegt intern `41bfd55372ea` (docs/pitfalls.md,
    # "Pfadform der Dateiliste"). Ein Lauf, der 35c6bd2b9bd2 errechnet, haette
    # damit stillschweigend einen FREMDEN Datensatz trainiert -- genau die
    # Fehlerklasse, gegen die `--cache-file` seit dem 2026-08-28 geschuetzt
    # ist, nur auf dem Weg, den jeder Lauf ohne Option nimmt. Deshalb
    # derselbe Waechter und derselbe harte Abbruch: KEIN stilles Laden, und
    # auch KEIN stiller Neubau (der wuerde die fremde Datei ueberschreiben,
    # also den Schaden vom 2026-09-16 wiederholen).
    #
    # Alt-Caches OHNE das Attribut (vor dem 2026-08-28 gebaut) werden damit
    # ebenfalls abgelehnt. Bewusst dasselbe Verhalten wie im
    # `--cache-file`-Pfad: ihr Fenster ist von aussen nicht feststellbar, und
    # "wird schon passen" ist bei einem Voll-Cache gegen ein per Val-Split
    # oder MOSAIC_DATA_EXCLUDE eingeschraenktes Fenster der stille
    # Obermengen-Fehler. Nachruesten ohne Neubau: `tools/stamp_cache_key.py`.
    # Zwei Regeln fuer denselben Waechter waeren ausserdem eine Einladung,
    # den strengeren Pfad zu meiden.
    #
    # NICHT geprueft wird `cache_path_override`: dort haelt der Aufrufer den
    # Schluessel selbst (Datei-Block-Namensraum `per_file_cache_key`), ein
    # FENSTER-Schluessel steht in so einer Datei gar nicht drin.
    # `cache_file_info` bleibt hier absichtlich None -- es ist die
    # Selbstauskunft der OPTION `--cache-file` fuer das Trainings-Manifest
    # (train.py:1483 traegt es nur unter dieser Option nach).
    if cache_file is None and cache_path_override is None and os.path.exists(cache_path_h5):
        _cd.verify_cache_file(cache_path_h5, wk, label="Cache-Fund ueber den Namen")
        print(f"📦 Namenspfad: '{os.path.basename(cache_path_h5)}' -- Schluessel "
              f"{wk.key} bestaetigt.", flush=True)
    return cache_path_h5, cache_file_info


# Felder mit Ersatzwert, wenn ein Alt-Cache sie nicht traegt: (Marker-Dataset,
# ((Attribut, Dataset), ...), Ersatz). Marker = erstes Dataset der Gruppe; die
# Gruppe wird nur GEMEINSAM gelesen bzw. ersetzt. Reihenfolge = Lese-Reihenfolge.
# Die Ersatzwerte kommen aus `ds` (Laenge, dtype von `values`), also erst NACH
# dem Lesen von `states`/`values` aufrufen.
def _fallback_ones(ds):
    return {"policy_weights": torch.ones(len(ds.states), dtype=torch.float32)}  # alter Cache ohne Gewicht -> alle 1.0


def _fallback_points(ds):
    return {"points_forecast": torch.zeros_like(ds.values)}  # alter Cache ohne Aux-Ziel -> 0.0


def _fallback_rounds(ds):
    return {"rounds": torch.zeros(len(ds.states), dtype=torch.int8)}  # kann durch den Schema-Marker im Cache-Key eigentlich nicht auftreten


def _fallback_root_q(ds):
    # Alt-Cache ohne root_q (siehe ROOT_Q_CACHE_FIELDS-Kommentar) -- Maske
    # komplett 0, identisch zu value_target_lambda=1.0 (Bestandsverhalten).
    return {"root_q": torch.zeros(len(ds.states), dtype=torch.float32),
            "root_q_mask": torch.zeros(len(ds.states), dtype=torch.float32)}


def _fallback_opp_points(ds):
    # Alt-Cache ohne den Task-#28-Kopf (siehe OPP_POINTS_CACHE_FIELDS-
    # Kommentar) -- Maske komplett 0, `values`/`points_forecast` bleiben
    # unberuehrt.
    return {"opp_points_forecast": torch.zeros_like(ds.values),
            "opp_points_mask": torch.zeros(len(ds.states), dtype=torch.float32)}


def _fallback_wdl(ds):
    # Task #34 (WDL_CACHE_FIELDS-Kommentar): kann durch den
    # VALUE_SCHEMA_VERSION=16-Marker im Cache-Key eigentlich nicht auftreten
    # (jeder Cache mit passendem Key wurde vom neuen Baucode geschrieben) --
    # defensiver Fallback trotzdem, gleiches Muster wie bei `rounds`.
    # 0.5 = neutral/uninformativ (kein Ziel bekannt), -1.0 = "Ausgang unbekannt"
    # (identisch zur Ownership-Konvention), NICHT 0.0 (das waere ein erfundenes
    # "Niederlage"-Label).
    return {"values_wdl": torch.full_like(ds.values, 0.5),
            "wdl_outcome": torch.full_like(ds.values, -1.0)}


def _fallback_ranking(ds):
    # Schema 19 (RANKING_CACHE_FIELDS): defensiver Fallback, kann durch den
    # VALUE_SCHEMA_VERSION=19-Marker im Cache-Key eigentlich nicht auftreten --
    # Maske komplett 0, IDs -1 (kein belegter Slot), Q 0.0.
    return {"ranking_action_ids": torch.full((len(ds.states), RANKING_TOPK), -1, dtype=torch.int16),
            "ranking_child_q": torch.zeros((len(ds.states), RANKING_TOPK), dtype=torch.float16),
            "ranking_mask": torch.zeros(len(ds.states), dtype=torch.float32)}


_DEFAULTED_GROUPS = (
    ("policy_weights", ("policy_weights",), _fallback_ones),
    ("points_forecast", ("points_forecast",), _fallback_points),
    ("rounds", ("rounds",), _fallback_rounds),
    ("root_q", ("root_q", "root_q_mask"), _fallback_root_q),
    ("opp_points_forecast", ("opp_points_forecast", "opp_points_mask"), _fallback_opp_points),
    ("values_wdl", ("values_wdl", "wdl_outcome"), _fallback_wdl),
    # K7: `ownership`, `endgame_margin`, `endgame_mask` werden nicht mehr gelesen
    # (Koepfe entfernt). Alt-Caches tragen sie noch, neue nicht; Schluessel
    # unveraendert (`RETIRED_CACHE_FIELDS`).
    ("ranking_action_ids", ("ranking_action_ids", "ranking_child_q", "ranking_mask"), _fallback_ranking),
)


def _read(hf, name):
    return torch.from_numpy(hf[name][:])


def _load_knob_fields(ds, hf, cache_path_h5, *, final_margin_active, margin_dist_active,
                      root_margin_active, value_weights_active):
    """Knopf-Felder: nur bei gesetztem Knopf gelesen. Fehlt das Feld trotz
    Knopf, ist der Schluessel falsch gebildet worden -- harter Abbruch statt
    eines stillen Laufs ohne das Feld."""
    # E2-Arm.
    if final_margin_active:
        if 'final_margin' not in hf:
            raise RuntimeError(
                f"HDF5-Cache {cache_path_h5}: MOSAIC_CACHE_FINAL_MARGIN=1, aber kein "
                f"Feld 'final_margin' -- der Cache wurde ohne den Knopf gebaut. "
                f"Bloecke und Monolith mit gesetztem Knopf neu bauen.")
        ds.final_margin = torch.from_numpy(hf['final_margin'][:])
    # Ast M: gleiche Regel wie E2 darueber.
    if margin_dist_active:
        if 'margin_eff_final' not in hf or 'margin_now' not in hf:
            raise RuntimeError(
                f"HDF5-Cache {cache_path_h5}: MOSAIC_CACHE_MARGIN_DIST=1, aber keine "
                f"Felder 'margin_eff_final'/'margin_now' -- der Cache wurde ohne den "
                f"Knopf gebaut. Bloecke und Monolith mit gesetztem Knopf neu bauen.")
        ds.margin_eff_final = torch.from_numpy(hf['margin_eff_final'][:])
        ds.margin_now = torch.from_numpy(hf['margin_now'][:])
    # g3 Faktor C: gleiche Regel wie oben.
    if root_margin_active:
        if 'root_margin_mean' not in hf or 'root_margin_sq_mean' not in hf:
            raise RuntimeError(
                f"HDF5-Cache {cache_path_h5}: MOSAIC_CACHE_ROOT_MARGIN_MOMENTS=1, aber "
                f"keine Felder 'root_margin_mean'/'root_margin_sq_mean' -- der Cache "
                f"wurde ohne den Knopf gebaut. Bloecke und Monolith mit gesetztem "
                f"Knopf neu bauen.")
        ds.root_margin_mean = torch.from_numpy(hf['root_margin_mean'][:])
        ds.root_margin_sq_mean = torch.from_numpy(hf['root_margin_sq_mean'][:])
    # par.5d: Wertmaske der Wuerfelphase, gleiche Regel wie oben.
    if value_weights_active:
        if 'value_weights' not in hf:
            raise RuntimeError(
                f"HDF5-Cache {cache_path_h5}: MOSAIC_MASK_DICE_PHASE_VALUE=1, aber kein "
                f"Feld 'value_weights' -- der Cache wurde ohne den Knopf gebaut. "
                f"Bloecke und Monolith mit gesetztem Knopf neu bauen.")
        ds.value_weights = torch.from_numpy(hf['value_weights'][:])


def load_window_cache(ds, cache_path_h5, *, final_margin_active, margin_dist_active,
                      root_margin_active, value_weights_active):
    """Liest den HDF5-Cache in die Tensor-Attribute von `ds` (states, policies,
    values, masks, ..., je nach Knopf die Zusatzfelder) und setzt
    `ds.bitpacked` sowie bei encoder "2d" `_planes_dataset_name`/`_planes_h5_path`
    (die Planes selbst werden NICHT gelesen, siehe unten)."""
    import h5py

    with h5py.File(cache_path_h5, 'r') as hf:
        ds.states = torch.from_numpy(hf['states'][:])
        # Duenne Policy-Ziele im RAM (sparse_policies.py; Fahrplan Stammdatei par.6c), Datei
        # unveraendert dicht; MOSAIC_POLICIES_DENSE=1 = Bestand.
        ds.policies = compact_policies(hf['policies'])
        ds.values = torch.from_numpy(hf['values'][:])
        # Bitpacking (RAM-Optimierung v21): selbstbeschreibend ueber
        # den Dataset-Namen (nicht ueber den aktuellen Env-Var-Stand)
        # -- `ds.bitpacked` steuert in `__getitem__`/train.py,
        # ob masks/planes noch gepackt sind (Entpacken passiert dann
        # EINMAL pro Batch, siehe `unpack_masks_batch`/
        # `unpack_planes_batch`). 'masks_packed' vorhanden <=> Cache
        # wurde OHNE MOSAIC_CACHE_NOPACK=1 gebaut.
        ds.bitpacked = 'masks_packed' in hf
        if ds.bitpacked:
            ds.masks = torch.from_numpy(hf['masks_packed'][:])  # [N,51] uint8, gepackt
        else:
            ds.masks = torch.from_numpy(hf['masks'][:])         # [N,406] uint8, Bestandsformat
        ds.moon_order_targets = torch.from_numpy(hf['moon_order_targets'][:])
        for marker, names, fallback in _DEFAULTED_GROUPS:
            if marker in hf:
                for name in names:
                    setattr(ds, name, _read(hf, name))
            else:
                for name, value in fallback(ds).items():
                    setattr(ds, name, value)
        _load_knob_fields(ds, hf, cache_path_h5,
                          final_margin_active=final_margin_active,
                          margin_dist_active=margin_dist_active,
                          root_margin_active=root_margin_active,
                          value_weights_active=value_weights_active)
        if ds.encoder == "2d":
            # Bitpacking (RAM-Optimierung v21): Dataset-Name
            # selbstbeschreibend, unabhaengig vom `ds.bitpacked`-
            # Wert oben (der ueber `masks_packed` bestimmt wird) --
            # beide werden zwar immer gemeinsam im selben Bauschritt
            # geschrieben, die getrennte Pruefung ist defensiv gegen
            # Cache-Korruption (klarer Fehler statt stillem Fallback).
            if 'planes_packed' in hf:
                ds._planes_dataset_name = 'planes_packed'
            elif 'planes' in hf:
                ds._planes_dataset_name = 'planes'
            else:
                raise RuntimeError(
                    f"HDF5-Cache {cache_path_h5} hat den '+enc2d_v2'-Key, aber weder "
                    f"'planes' noch 'planes_packed' -- Cache-Korruption? Datei loeschen "
                    f"und neu bauen lassen."
                )
            # RAM-Fix: NICHT `hf['planes...'][:]` (voller Einlese-Sog),
            # nur den Pfad merken -- `_open_planes_h5` oeffnet lazy
            # einen eigenen, separaten Handle (dieser `with`-Block
            # schliesst `hf` gleich).
            ds._planes_h5_path = _cd._resolve_planes_h5_path(cache_path_h5)
        else:
            ds._planes_h5_path = None
            ds._planes_dataset_name = None


# Pflichtfelder beim Schreiben, in Erstellungsreihenfolge. Schluessel = Name im
# `arrays`-Dict von `corpus_build.build_record_arrays` = Dataset-Name im Cache =
# Attributname am Datensatz; einzige Ausnahme `masks` (Dataset `masks_packed`
# bei gepacktem Format).
_CORE_FIELDS = (
    "states", "policies", "values", "masks", "moon_order_targets", "policy_weights",
    "points_forecast", "rounds", "root_q", "root_q_mask", "opp_points_forecast",
    "opp_points_mask", "values_wdl", "wdl_outcome", "ranking_action_ids",
    "ranking_child_q", "ranking_mask",
)

# Knopf-Felder: je Gruppe nur, wenn das ERSTE Feld nicht None ist (die Felder
# einer Gruppe entstehen immer gemeinsam). Reihenfolge = Erstellungsreihenfolge,
# `planes` kommt danach (eigener Name, eigenes Attribut).
_OPTIONAL_GROUPS = (
    ("final_margin",),
    ("margin_eff_final", "margin_now"),
    ("root_margin_mean", "root_margin_sq_mean"),
    ("value_weights",),
)


def write_window_cache(cache_path_h5, arrays, *, bitpacked, wk):
    """Schreibt `arrays` (`corpus_build`, nach dem Packen) als HDF5-Cache und praegt
    ihm den Fenster-Schluessel auf."""
    import h5py

    planes_orig_shape = (NUM_PLANES_CHANNELS, 6, 6)
    masks_key = 'masks_packed' if bitpacked else 'masks'
    planes_key = 'planes_packed' if bitpacked else 'planes'
    compression = _cd.CACHE_COMPRESSION
    with h5py.File(cache_path_h5, 'w') as hf:
        for name in _CORE_FIELDS:
            if name == "masks":
                hf.create_dataset(masks_key, data=arrays[name], **compression)
                if bitpacked:
                    hf[masks_key].attrs['orig_count'] = NUM_ACTIONS
            else:
                hf.create_dataset(name, data=arrays[name], **compression)
        for group in _OPTIONAL_GROUPS:
            if arrays[group[0]] is not None:
                for name in group:
                    hf.create_dataset(name, data=arrays[name], **compression)
        if arrays["planes"] is not None:
            hf.create_dataset(planes_key, data=arrays["planes"], **compression)
            if bitpacked:
                hf[planes_key].attrs['orig_shape'] = planes_orig_shape
        # Selbstauskunft der Datei (2026-08-28): fuer welches Fenster
        # ist dieser Cache gebaut? Ohne das Attribut kann `--cache-file`
        # eine vorgelegte Datei nicht pruefen -- und ein ungeprueft
        # benutzter Cache ist genau der stille Obermengen-Fehler
        # (Voll-Korpus-Cache gegen ein Val-Split-Fenster). Reines
        # Zusatz-Attribut: Datasets, dtypes und Werte sind unberuehrt,
        # jeder Lesepfad sieht dieselbe Datei wie vorher.
        _cd.stamp_cache_key_attrs(hf, wk)


def attach_built_arrays(ds, arrays, cache_path_h5, *, bitpacked):
    """Haengt die frisch gebauten (und geschriebenen) Arrays als Tensoren an `ds`.

    `planes` wird NICHT behalten: RAM-Fix -- `planes` (die groesste Einzelstruktur,
    ~3,6 GB beim vollen Korpus, dank Bitpacking jetzt ~450 MB) wird NACH dem
    Schreiben verworfen statt als `ds.planes` fuer die gesamte Trainingsdauer im
    RAM zu bleiben; `_open_planes_h5` liest ab jetzt lazy aus der gerade
    geschriebenen Datei, identisch zum Cache-Lade-Pfad.
    Hinweis: `_resolve_planes_h5_path` liest hier NUR den Pfad um -- die Datei
    selbst wird weiterhin unter `cache_path_h5` (regulaerer Ort) geschrieben;
    ein Override muesste die frisch geschriebene Datei zusaetzlich manuell an den
    Override-Ort kopieren."""
    planes = arrays.pop("planes")
    planes_key = 'planes_packed' if bitpacked else 'planes'
    ds._planes_dataset_name = planes_key if planes is not None else None
    ds._planes_h5_path = _cd._resolve_planes_h5_path(cache_path_h5) if planes is not None else None
    del planes

    ds.states = torch.from_numpy(arrays["states"])
    ds.policies = compact_policies(arrays.pop("policies"))
    for name in _CORE_FIELDS[2:]:
        setattr(ds, name, torch.from_numpy(arrays[name]))
    for group in _OPTIONAL_GROUPS:
        if arrays[group[0]] is not None:
            for name in group:
                setattr(ds, name, torch.from_numpy(arrays[name]))
