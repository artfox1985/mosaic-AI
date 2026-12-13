# -*- coding: utf-8 -*-
"""Die KORPUS-Pipeline: aus Partiedateien wird ein Trainingsdatensatz.

Herausgeloest aus `neural_net.py` am 2026-08-27. Die Datei hiess "neural_net"
und trug zu 40 Prozent etwas anderes: `MosaicDataset` allein war 1.161 von
2.933 Zeilen. Der Name versprach die Netze, drin lag der Datenweg.

ABHAENGIGKEIT EINSEITIG: dieses Modul importiert aus `neural_net`, nie
umgekehrt. Geprueft vor dem Schnitt -- die Netze benutzen nichts aus der
Datenseite, `MosaicDataset` benutzt kein Netz. Ein Rueckexport in
`neural_net` waere bequemer fuer alte Aufrufstellen, haette aber einen
Importzyklus erzeugt, der nur wegen der Reihenfolge im Dateikoerper haelt.

Verhaltensneutral: der Rumpf ist zeilenweise der bisherige. Belegt gegen
denselben Trainingslauf wie B (`--train-file-limit 6 --epochs 2 --seed 4242`),
dessen `epoch_history` bitgleich bleiben muss.
"""

import os
import glob
from corpus_io import load_records_fh as _load_records_fh
import re
import json
import math
import pickle
import statistics
from typing import NamedTuple
import numpy as np
import torch
import torch.nn as nn
from torch.utils.data import Dataset
from file_cache_key import per_file_cache_key, _special_planes_off_key  # noqa: F401
from sparse_policies import SparsePolicies, compact_policies  # duenne Policy-Ziele im RAM
from trajectory_bootstrap import (confidence_bootstrap_value, format_margin_counts,
                                  format_trajectory_counts, margin_bootstrap_value,
                                  mixed_bootstrap_value, trajectory_bootstrap_values,
                                  trajectory_confidence_values, trajectory_lambda_values)
# reach_target: nur noch fuer das Material des Fenster-Schluessels
# (`window_cache_key`, Zweig `conjunction_head`), der seit K7 unveraendert bleibt.
from reach_target import (REACH_K1_MIN_ROUND, REACH_BUF_CAP,
                          reach_target_k1_active, reach_buffer_mode)
from config import (NUM_ACTIONS, HIDDEN_SIZE,
                    POINTS_DIST_BINS)

from neural_net import (  # einseitig, siehe Modulkopf
    DESTRETCH_A,
    DESTRETCH_B,
    NUM_BINARY_PLANES_CHANNELS,
    NUM_PLANES_CHANNELS,
    PLANES_BINARY_BITS,
    PLANES_PACKED_ROW_BYTES,
    PLANES_RAW_VALUE_BYTES,
    POLICY_TARGET_SHARPEN_EXPONENT,
    RANKING_TOPK,
    TD_LAMBDA,
    VALUE_SCALE,
    VALUE_SCHEMA_VERSION,
    VALUE_TARGET_VARIANTS,
    LEGACY_STRETCHED_PREFIXES,
    V20_CARRIER_SHORTCUT_PREFIXES,
    _IGNORE_PTV,
    action_to_id,
    state_to_planes,
    state_to_tensor,
    tiling_cell_action_id_of,
)


# Codepflege-Audit 2026-08-27 (Befund-1-Haertung): Merker je Manifest-Pfad,
# damit der Hinweis auf ein FEHLENDES Traeger-Manifest genau einmal je Pfad
# und Prozess im Log steht statt bei jedem Datensatz-Aufbau erneut.
_CARRIER_MANIFEST_NOTICE_SHOWN: set = set()


def _destretch_prob(p: float) -> float:
    """Platt-Streckung einer gestauchten Alt-Kopf-'Wahrscheinlichkeit'."""
    p = min(max(p, 1e-6), 1.0 - 1e-6)
    z = math.log(p / (1.0 - p))
    return 1.0 / (1.0 + math.exp(-(DESTRETCH_A + DESTRETCH_B * z)))


def _bootstrap_coherence_mode() -> str:
    """MOSAIC_BOOTSTRAP_COHERENCE: Arm K -- Kohaerenz der Bootstrap-Haelfte.

    Vorregistriert in `evaluations/PREREG_heuristic_v2_long_rows.md` par.3b.3
    ("Arm K -- Bootstrap-Kohaerenz"), eingetaktet VOR das v23-Training
    (`PREREG_v23_window.md` par.4a2, Nutzer-Entscheid 2026-08-29).

    Befund-Basis (Stufe 0, 2026-08-27, bootstrap_plate_damping.json): die
    beiden gespeicherten `bootstrap_value`-Eintraege eines Zustands summieren
    sich auf ~1,13-1,14 statt auf 1 -- das Label-Netz ist beidseitig um
    ~+0,05 zu optimistisch. `MIRROR_OTHER_VAL` steht auf `false`
    (net_mcts.rs:670), beide Werte kommen also aus zwei unabhaengigen
    Vorwaertspaessen; nichts zwingt sie auf Summe 1.

    Modi:
      "off"  -- Default, Bestandsverhalten BIT-IDENTISCH (kein Key-Zusatz).
      "sum1" -- die beiden Bootstrap-Wahrscheinlichkeiten eines Zustands
                werden VOR dem TD-Blend auf Summe 1 normiert.

    Warum "sum1" und nicht die ebenfalls registrierte affine Versatz-
    Korrektur: der Versatz existiert nur auf der LEHRER-Verteilung
    (platt_fit_v21.json findet auf dem Frozen-Set A=-0,0033, B=0,906, also
    praktisch keinen). Eine auf hv2 gefittete Konstante auf den v22-b05-
    Korpus anzuwenden waere genau die Falle "nie auf der falschen Verteilung
    eichen". Die Summen-Normierung braucht keine gefittete Konstante -- sie
    erzwingt die Kohaerenz je Zustand aus den Daten dieses Zustands.

    Ein Tippfehler ist ein harter Abbruch, kein stilles "off": ein Knopf, der
    unbemerkt wirkungslos bleibt, ist die Fehlerklasse, gegen die
    "+f32_v1"/"+nopack_v1" gebaut sind.
    """
    mode = os.environ.get("MOSAIC_BOOTSTRAP_COHERENCE", "off").strip().lower()
    if mode not in ("off", "sum1"):
        raise ValueError(
            f"MOSAIC_BOOTSTRAP_COHERENCE={mode!r} unbekannt -- erlaubt sind "
            "'off' (Default) und 'sum1' (Arm K, par.3b.3).")
    return mode


def _cache_f32_active() -> bool:
    """MOSAIC_CACHE_F32: float32 statt float16 fuer states/policies im Cache.

    EINE Quelle fuer Key und Schreibweg -- vorher las nur der Schreibweg den
    Knopf, und der Key wusste nichts davon (Befund 2026-08-26).
    """
    return os.environ.get("MOSAIC_CACHE_F32") == "1"


def _is_policy_carrier(basename, carrier_set, carrier_prefixes, v20_wdl_generator):
    """Entscheidet, ob eine Self-Play-Datei Policy-Ziele traegt (pol_w>0-Vorfrage).

    Schema 17 (v20) hatte hier einen Kurzschluss: JEDE Datei eines
    WDL-Generators trug automatisch Policy, egal ob sie im Manifest gelistet
    war -- fuer v20 harmlos (dort SOLLTEN alle v19wdl-Sockel-Dateien tragen),
    fuer v21 falsch (nur ein Teilsatz der v19wdl-Dateien soll Traeger sein).

    `v20_wdl_generator` traegt genau diesen eingefrorenen Kurzschluss und
    kommt aus `V20_CARRIER_SHORTCUT_PREFIXES`. Bis 2026-08-27 war das
    dieselbe Groesse wie das Entstauchungs-Flag `bootstrap_native`; seit der
    Semantik-Umkehr dort (nativ ist Default, siehe
    `LEGACY_STRETCHED_PREFIXES`) sind es ZWEI Fragen mit zwei Konstanten.
    Wer sie wieder zusammenlegt, macht mit dem umgedrehten Flag still ALLE
    Dateien zu Policy-Traegern.

    - `carrier_set is None` (kein Manifest gefunden): JEDE Datei traegt
      (Bestandsverhalten, manifest-unabhaengig).
    - `carrier_prefixes is None` (Manifest OHNE das neue Feld = v20-Schema):
      Alt-Verhalten EXAKT erhalten, inkl. WDL-Generator-Kurzschluss --
      Rueckwaerts-Kompatibilitaet/bit-identische v20-Caches sind Pflicht.
    - `carrier_prefixes` vorhanden (auch als leere Liste; v21+-Schema): der
      Kurzschluss wird NICHT mehr benutzt. Traeger ist nur,
      wer im `carrier_set` gelistet ist ODER dessen Basename mit einem der
      Praefixe beginnt (str.startswith -- "selfplay_v20wdl_" matcht NICHT
      "selfplay_v20wdlsw_...", der Unterstrich ist Teil des Praefixes).
    """
    if carrier_set is None:
        return True
    if carrier_prefixes is None:
        return v20_wdl_generator or basename in carrier_set
    return basename in carrier_set or basename.startswith(tuple(carrier_prefixes))


def _ranking_topk_pairs(action_ids, qs, k):
    """Waehlt bis zu `k` (Aktions-ID, Q)-Paare aus `zip(action_ids, qs)` --
    bei <=k Paaren werden ALLE unveraendert (Original-Reihenfolge)
    uebernommen, bei >k Paaren die `k` mit der GROESSTEN Abweichung vom
    Median-Q (siehe RANKING_CACHE_FIELDS-Kommentar oben: das sind die
    informativsten Paare fuer den |dq|>Margin-Filter des Ranking-Loss,
    nicht die ersten `k` in Sucheihenfolge). Reine Hilfsfunktion, isoliert
    unit-testbar."""
    n = len(action_ids)
    if n <= k:
        return list(zip(action_ids, qs))
    median_q = statistics.median(qs)
    order = sorted(range(n), key=lambda i: abs(qs[i] - median_q), reverse=True)[:k]
    return [(action_ids[i], qs[i]) for i in order]


# ── Bitpacking planes/masks (RAM-Optimierung v21, 2026-08-07) ──────────────
# PREREG_v21_window.md, Abschnitt "RAM-Voraussetzung": das ~4,8-Mio-Zustaende-
# Fenster passt im heutigen Cache-Format (planes uint8 [76,6,6]=2.736 B,
# masks uint8 [406]=406 B) nicht mehr komfortabel in 32 GB RAM. `masks` ist
# STRIKT binaer, `planes` war es bis 2026-08-27 ebenfalls --
# np.packbits/np.unpackbits packt 8 Bits verlustfrei in 1 Byte.
#
# SEITHER GILT DAS NUR NOCH FUER DIE ERSTEN `NUM_BINARY_PLANES_CHANNELS`
# planes-Kanaele: die zwei Spezialfeld-Kanaele tragen Werte 1..6 bzw. 0..3.
# Fuer sie ist `_pack_planes` (unten) zustaendig, NICHT `_pack_bits`.
#
# LAYOUT (exakt): pro Sample wird das Feld zuerst C-kontiguos auf 1D
# geflacht (planes [79,6,6] -> [2844], masks ist bereits 1D [406]),
# anschliessend `np.packbits(..., axis=-1)` -- NumPy-Standard-Bitreihenfolge
# 'big': Bit-Index 0 des flachen Arrays landet im HOECHSTWERTIGEN Bit (0x80)
# des ERSTEN Ausgabe-Bytes. masks: 406 Bit / 8 = 50,75 -> 51 Byte (letztes
# Byte hat 2 Padding-Nullbits). Entpacken mit `np.unpackbits(..., count=K)`
# schneidet das Padding exakt wieder ab -- `count` ist deshalb
# Pflichtparameter, kein optionales Detail.
#
# planes ZWEITEILIG (seit 2026-08-27): die ersten 77*36 = 2.772 Bit werden
# gepackt (-> 346,5 -> 347 Byte, letztes Byte mit 4 Padding-Nullbits), die
# restlichen 2*36 = 72 Werte haengen ROH (uint8) dahinter -> 419 Byte je
# Sample. Die Grenzkonstanten stehen in `neural_net.py`
# (PLANES_BINARY_BITS / PLANES_PACKED_BINARY_BYTES / PLANES_RAW_VALUE_BYTES /
# PLANES_PACKED_ROW_BYTES) und werden von beiden Seiten benutzt.
def _pack_bits(arr: np.ndarray) -> np.ndarray:
    """Bitpackt ein striktes 0/1-uint8-Array entlang der letzten Achse.
    [..., K] -> [..., ceil(K/8)]. Siehe Kopf-Kommentar fuer das exakte
    Layout (Bitreihenfolge 'big', Padding-Konvention)."""
    return np.packbits(arr, axis=-1)


def _pack_planes(arr: np.ndarray) -> np.ndarray:
    """Packt einen planes-Block [N,C,6,6] uint8 -> [N,PLANES_PACKED_ROW_BYTES].

    NICHT einfach `_pack_bits` auf alles: `np.packbits` liest jeden Wert != 0
    als gesetztes Bit. Seit den zwei Spezialfeld-Kanaelen (Ertrag 1..6,
    Abstand 0..3, `neural_net.py::state_to_planes`) ist der Block NICHT mehr
    durchweg binaer -- ein Voll-Pack haette diese Werte still auf 0/1
    plattgedrueckt, ohne Fehlermeldung und ohne Absturz.

    Aufteilung: die ersten `NUM_BINARY_PLANES_CHANNELS` Kanaele werden wie
    bisher bitgepackt, die wertetragenden Kanaele dahinter bleiben ROH
    (uint8). Umkehrfunktion: `neural_net.py::unpack_planes_batch` -- beide
    Seiten benutzen dieselben Grenzkonstanten aus `neural_net`.
    """
    n = len(arr)
    assert arr.shape[1:] == (NUM_PLANES_CHANNELS, 6, 6), (
        f"_pack_planes erwartet [N,{NUM_PLANES_CHANNELS},6,6], bekam {arr.shape}")
    flat = arr.reshape(n, -1)
    binary_part = flat[:, :PLANES_BINARY_BITS]
    # Waechter statt Vertrauen: EIN voller uint8-Reduktionslauf (Sekunden auf
    # dem vollen Korpus) gegen einen stillen Datenfehler, der sonst erst
    # Messungen spaeter auffiele. Feuert, sobald jemand einen wertetragenden
    # Kanal VOR die Grenze legt.
    if n and int(binary_part.max()) > 1:
        raise ValueError(
            f"_pack_planes: die ersten {NUM_BINARY_PLANES_CHANNELS} planes-Kanaele muessen "
            f"strikt binaer sein, gefunden wurde der Wert {int(binary_part.max())}. "
            "Ein wertetragender Kanal gehoert HINTER NUM_BINARY_PLANES_CHANNELS "
            "(neural_net.py), sonst drueckt np.packbits ihn still auf 0/1.")
    packed = _pack_bits(binary_part)
    if PLANES_RAW_VALUE_BYTES:
        packed = np.concatenate([packed, flat[:, PLANES_BINARY_BITS:]], axis=-1)
    assert packed.shape[1] == PLANES_PACKED_ROW_BYTES, (
        f"_pack_planes: Zeilenbreite {packed.shape[1]} != PLANES_PACKED_ROW_BYTES "
        f"{PLANES_PACKED_ROW_BYTES} -- Grenzkonstanten und Packen laufen auseinander")
    return packed


def _resolve_planes_h5_path(cache_path_h5: str) -> str:
    """DIAGNOSE-Override (2026-07-31, Task #11 Phase 2, fs_2d_s1-Absturz-
    Untersuchung): wenn `MOSAIC_PLANES_H5_DIR` gesetzt ist, wird der lazy
    Planes-HDF5-Handle (`MosaicDataset._open_planes_h5`) aus DIESEM Ordner
    statt aus `cache_path_h5`s eigentlichem Ordner geoeffnet (gleicher
    Dateiname, nur andere Directory) -- Ausschlusstest, ob ein
    stundenlang offen gehaltener h5py-Handle auf eine OneDrive-synchronisierte
    Datei (`data/` liegt unter OneDrive, siehe Memory
    "OneDrive-Dateiverschwinde-Vorfaelle") die stillen Abstuerze verursacht.
    Standardverhalten (Env-Var NICHT gesetzt) ist UNVERAENDERT: `cache_path_h5`
    selbst. NUR die Planes-Datei ist betroffen -- die uebrigen (Flach-)Felder
    bleiben auf dem regulaeren `data_dir`-Pfad, da nur der 2D-Pfad je
    abgestuerzt ist."""
    override_dir = os.environ.get("MOSAIC_PLANES_H5_DIR")
    if not override_dir:
        return cache_path_h5
    resolved = os.path.join(override_dir, os.path.basename(cache_path_h5))
    print(f"⚠️  DIAGNOSE-Override MOSAIC_PLANES_H5_DIR aktiv: Planes werden aus "
          f"'{resolved}' gelesen statt '{cache_path_h5}'.")
    return resolved


# Schluessel-Attribute im HDF5-Cache (PREREG_cache_build_time.md par.6, Schritt
# 2c "vorab gebauten Cache verdrahten"). Ein vorab gebauter Cache ist nur dann
# gefahrlos benutzbar, wenn die Datei SELBST sagt, fuer welches Fenster sie
# gebaut wurde -- sonst waere `--cache-file` genau die Fehlerklasse, gegen die
# `+nopack_v1`/`+f32_v1`/`+bsnative_default_v1` gebaut sind: ein Knopf, der
# still den falschen Korpus trainiert. Deshalb sind das DATEI-Attribute (nicht
# Dataset-Attribute): `build_cache_parallel.merge` kopiert nur Dataset-Attribute
# der Teilbloecke, ein Block-Schluessel kann also nicht versehentlich als
# Fenster-Schluessel im zusammengefuegten Cache landen.
# Kompressionsfilter aller Trainings-Caches. Bis 2026-11-21 lzf; unter h5py 3.16.0 mit
# HDF5 2.0.0 (Windows) endet das Schliessen einer Datei mit lzf-Datensatz im Stack-Overflow
# (Prozess stirbt mit Exit 127, docs/pitfalls.md). gzip ist in jedem HDF5 eingebaut. Der
# Filter aendert nur die Ablage auf Platte, nicht den gelesenen Inhalt (Bit-Tor aus
# PREREG_cache_build_time.md par.4 unberuehrt); lzf-Caches von frueher werden gelesen,
# soweit h5py sie lesen kann (unter 3.16 nicht geprueft, kein lzf-Cache im Baum).
CACHE_COMPRESSION = {"compression": "gzip", "compression_opts": 1}

CACHE_KEY_ATTR = "mosaic_cache_key"            # md5[:12], identisch zum Dateinamen-Key
CACHE_KEY_FULL_ATTR = "mosaic_cache_key_full"  # voller md5-Hexdigest (Waechter-Vergleich)
CACHE_KEY_ATTRS_VERSION = 1


class WindowCacheKey(NamedTuple):
    """Ergebnis von `window_cache_key` -- Fenster-Schluessel plus alles, was auf
    dem Weg dorthin ohnehin aufgeloest wurde (gefilterte Dateiliste,
    Traeger-Manifest, Packmodus). EINE Quelle fuer Schluessel und Bauweg:
    `MosaicDataset.__init__` liest diese Felder statt sie ein zweites Mal aus
    der Umgebung zu holen."""
    files: list
    policy_carrier_set: object      # frozenset | None
    carrier_prefixes: object        # list | None
    cache_nopack: bool
    key: str                        # md5[:12]
    key_full: str                   # voller md5-Hexdigest
    material: str                   # das Schluesselmaterial selbst (Diagnose)


def moon_target_from_policy(step):
    """Die von der SUCHE bevorzugte Mondstapel-Reihenfolge aus `policy`.

    `PREREG_moon_stack_order.md` par.12.1, Arm v29-b04 (`--moon-target-source
    played`). Ersetzt das Feld `moon_order_target`, das laut par.12.0 ein No-Op
    ist: sein Bewerter (`solve_round_final_score`) liest die Fabriken nicht, das
    Label ist IMMER die kanonische Reihenfolge, und der Kopf hat mit Gewicht 1,0
    auf eine Konstante trainiert.

    DIE QUELLE: bei aktivem Fan-out (`moon_order_variants = 1`, der Stand der
    v29-Erzeugung) faechert die Suche die Permutationen als eigene Kandidaten
    auf. Jeder `policy`-Eintrag traegt deshalb seine `moon_order` MIT
    Besuchswahrscheinlichkeit -- der Korpus enthaelt die Verteilung bereits, es
    braucht KEINE neue Erzeugung.

    ZUR BENENNUNG: "played" ist der in par.12.1 registrierte Name, gemeint ist
    aber genau die SUCHVERTEILUNG. Der Korpus haelt nicht fest, welche Aktion
    gesampelt wurde, sondern wie oft die Suche jede besucht hat. Fuer ein
    Trainingsziel ist das die bessere Groesse; der Name ist nur ungenau.

    Rueckgabe: Liste der Farbnamen in gewaehlter Reihenfolge, oder None.
    """
    groups = {}
    for pe in step.get("policy") or []:
        a = pe.get("action") or {}
        if a.get("type") != "stone":
            continue
        seq = a.get("moon_order")
        if not seq:
            continue
        base = (a.get("color"), a.get("factory_index"), a.get("row"))
        groups.setdefault(base, []).append((float(pe.get("prob", 0.0)), list(seq)))
    if not groups:
        return None
    # Die gespielte BASIS ist die mit der groessten Gesamtmasse; innerhalb davon
    # die Reihenfolge mit der groessten Einzelmasse. Gleichstand faellt auf die
    # erste Nennung zurueck -- das ist die Reihenfolge, die `unique_moon_orders`
    # zuerst erzeugt, also die kanonische (net_mcts.rs `unique_moon_orders`).
    best_base = max(groups.items(), key=lambda kv: sum(p for p, _ in kv[1]))[1]
    return max(best_base, key=lambda ps: ps[0])[1]


def restrict_mask_to_dice_place_ids(mask, step, policy_ids):
    """Klasse W, Platzwahl-Record (`PREREG_asymmetric_selfplay.md` par.3c).

    Ein Record mit `dice_place_ids` beschreibt die Platzwahl der GEWUERFELTEN
    Platte. Der Pin, der die Wahl auf diese Platte einschraenkt, steht nicht in
    `state_to_json`; ohne Zusatz saehe das Training alle legalen Plattenaktionen
    des Zustands als Alternativen und lernte, die gewuerfelte Platte zu
    bevorzugen. Darum laeuft der Policy-Verlust hier NUR ueber diese IDs: die
    Legalitaetsmaske wird durch eine Maske aus genau `dice_place_ids` ersetzt
    (plus die Policy-Aktionen, Selbstkonsistenz wie in der Bauschleife; sie
    liegen per Konstruktion in der Teilmenge, self_play.rs `dice_place_record`).

    Ohne das Feld kommt `mask` unveraendert zurueck (jeder Korpus ohne Klasse W,
    byte-identisch). KEINE Cache-Schluessel-Komponente, Begruendung wie bei
    `fallback_random_action`: kein Knopf, die Maske gilt immer, sobald das Feld
    im Record steht, und kein vorhandener Korpus kann das Feld tragen (es
    entsteht erst mit dem Bau par.3c, HERLEITUNG: kein Wheel aus diesem Stand
    gebaut, also keine Erzeugung damit).
    """
    ids = step.get("dice_place_ids")
    if ids is None:
        return mask
    out = np.zeros_like(mask)
    for i in ids:
        out[int(i)] = 1.0
    for i in policy_ids:
        out[int(i)] = 1.0
    return out


def tiling_cell_policy_target(step):
    """S1 des Netz-Tilings (`PREREG_entity_net_tiling.md` par.4i-b Punkt 3): das
    Zell-Ziel eines Tiling-Records, oder None.

    Ein Ziel gibt es GENAU dann, wenn der S0-Waehler den Schritt bestimmt hat
    (`tiling_choice.chooser == "s0"`, Runde 1-4 mit Netz, self_play.rs
    `tiling_choice_field`) UND der Schritt eine Platzierung ist (gespielte Aktion
    vom Typ "tiling" mit `space_index`). Loeser-Records (`"solver"`, darunter
    Runde 5), S1-Records (`"s1"`, das Netz hat selbst gewaehlt), Chip-Schritte
    (`use_chips`) und das Ende (`end_tiling`) liefern None: ob platziert, Chips
    gesetzt oder beendet wird, entscheidet weiter S0, nicht S1 (Punkt 2).

    Rueckgabe `(target_id, legal_ids)`: `target_id` = Zell-ID 415..450 der gespielten
    Platzierung, `legal_ids` = sortierte Zell-IDs aller legalen Platzierungen aus
    `valid_actions` plus das Ziel selbst (Selbstkonsistenz wie in der
    Bauschleife). Die Maske laeuft damit NUR ueber Zellen: der Policy-Verlust
    vergleicht Zellen untereinander, nicht Zellen gegen Chips oder Ende.
    """
    choice = step.get("tiling_choice")
    if not isinstance(choice, dict) or choice.get("chooser") != "s0":
        return None
    policy = step.get("policy") or []
    if len(policy) != 1:
        return None
    target = tiling_cell_action_id_of(policy[0].get("action") or {})
    if target is None:
        return None
    legal = {target}
    for a in step.get("valid_actions") or []:
        cid = tiling_cell_action_id_of(a)
        if cid is not None:
            legal.add(cid)
    return target, sorted(legal)


def tiling_cell_policy_distribution(step):
    """Zell-Ziel eines Tiling-Records als VERTEILUNG, oder None (Knopf
    `MOSAIC_TILING_CELL_POLICY`, `PREREG_entity_net_tiling.md` par.4i-b Punkt 3 und
    par.4i S2).

    * `chooser == "s0"`: das One-hot aus `tiling_cell_policy_target` (Masse 1 auf der
      gespielten Zelle).
    * `chooser == "s2"`: das completed-Q-Ziel der Minisuche, das die Engine in
      `policy` schreibt (self_play.rs `tiling_step_with_variant`, gespielte Zelle als
      erster Eintrag, je legaler Platzierung ein Eintrag). Gelesen als volle
      Verteilung ueber die Zell-IDs: Massen auf derselben Zell-ID werden addiert,
      dann auf Summe 1 normiert. None, wenn ein Eintrag keine Platzierung mit
      `space_index` ist, eine Masse nicht endlich oder negativ ist oder die Summe
      nicht positiv ist (kein geratenes Ziel).
    * jeder andere Waehler: None.

    Rueckgabe `(probs, legal_ids)`: `probs` = Dict Zell-ID -> Masse (Summe 1),
    `legal_ids` = sortierte Zell-IDs aller legalen Platzierungen aus
    `valid_actions` plus alle Zell-IDs mit Masse (Selbstkonsistenz wie in der
    Bauschleife). Ausserhalb von `legal_ids` ist das Ziel null.
    """
    choice = step.get("tiling_choice")
    chooser = choice.get("chooser") if isinstance(choice, dict) else None
    if chooser == "s0":
        tgt = tiling_cell_policy_target(step)
        if tgt is None:
            return None
        target, legal = tgt
        return {target: 1.0}, legal
    if chooser != "s2":
        return None
    policy = step.get("policy") or []
    if not policy:
        return None
    probs = {}
    for pe in policy:
        cid = tiling_cell_action_id_of(pe.get("action") or {})
        try:
            p = float(pe.get("prob"))
        except (TypeError, ValueError):
            return None
        if cid is None or not np.isfinite(p) or p < 0.0:
            return None
        probs[cid] = probs.get(cid, 0.0) + p
    total = sum(probs.values())
    if not total > 0.0:
        return None
    probs = {c: p / total for c, p in probs.items()}
    legal = set(probs)
    for a in step.get("valid_actions") or []:
        cid = tiling_cell_action_id_of(a)
        if cid is not None:
            legal.add(cid)
    return probs, sorted(legal)


def asymmetric_policy_masked(step, own_q_eps, mask_dice_trigger) -> bool:
    """Klasse S/W (`PREREG_asymmetric_selfplay.md` par.3/par.3a): nimmt die
    Bauschleife diesem Record das Policy-Ziel weg?

    * S-Maske (`own_q_eps` nicht None, Knopf `MOSAIC_AGGR_OWN_Q_EPS`): Record der
      Stoerer-Seite (`player == aggr_side`) mit `own_q_gap > own_q_eps`. Der Zug
      des Stoerers war nach dem EIGENEN Wert nicht fast gleichwertig -- als
      Policy-Ziel waere er Stoeren um den Preis eigener Staerke. Ein
      Stoerer-Record OHNE `own_q_gap` (keine echte Suche) bleibt unberuehrt:
      sein Ziel ist ohnehin eine Eins auf dem einzigen bzw. Vorzugs-Zug.
    * W-Maske (`mask_dice_trigger`, Knopf `MOSAIC_MASK_DICE_TRIGGER`): Ausloeser-
      Record (`dice_trigger: true`) -- der Zug der Suche wurde vom Wuerfel
      ersetzt (F2 behaelt ihn im Bestand).

    Wertziele bleiben in beiden Faellen (Nutzer, Prereg par.2/par.3). Ohne Knoepfe
    `False` fuer JEDEN Record -- Datensatz byte-identisch.
    """
    if own_q_eps is not None:
        gap = step.get("own_q_gap")
        side = step.get("aggr_side")
        if gap is not None and side is not None and step.get("player") == side and float(gap) > own_q_eps:
            return True
    if mask_dice_trigger and step.get("dice_trigger") is True:
        return True
    return False


def dice_phase_value_weight(step) -> float:
    """Klasse W, Eroeffnungs-Wuerfel (`PREREG_asymmetric_selfplay.md` par.5d):
    Wertgewicht eines Records unter `MOSAIC_MASK_DICE_PHASE_VALUE=1`.

    0.0 fuer Records aus der Wuerfelphase (`dice_phase: true`, BEIDE Seiten):
    solange kuenftige Wuerfelplatten ausstehen, die die Stellung nicht zeigt, ist
    der Ausgang aus dem Zustand nicht erklaerbar (par.5a/par.5b1, Versatz). Sonst
    1.0, auch fuer jeden Record ohne das Feld (Bestand, G-G-Partien). Policy-Ziele
    beruehrt die Regel nicht. Nur unter dem Knopf aufgerufen; ohne Knopf entsteht
    das Feld `value_weights` gar nicht.
    """
    return 0.0 if step.get("dice_phase") is True else 1.0


def final_margin_of_step(step) -> float:
    """E2-Arm: rohe Endmarge eines Records in Punkten aus Sicht des Ziehers.

    `scores_unclamped[p] - scores_unclamped[1-p]` mit `p = step["player"]`,
    Rueckfall `scores` fuer Records ohne das ungeklemmte Feld -- dieselbe Quelle
    wie das Wertziel der Bauschleife (`scores_src`) und wie der Vortest-Leser
    (`PREREG_evaluator_pretests.md` par.2/par.4). NaN, wenn der Ausgang
    unbekannt ist: kein `scores`/`winner` ODER `completed is False`, also exakt
    die Faelle, in denen `wdl_outcome` den Sentinel -1 traegt (Audit-F2).
    Gleichstaende bleiben 0.0; welche Seite sie gewinnt, sagt `winner`.
    """
    if "scores" not in step or "winner" not in step:
        return float("nan")
    if step.get("completed", True) is False:
        return float("nan")
    p = int(step["player"])
    scores = step.get("scores_unclamped", step["scores"])
    return float(scores[p]) - float(scores[1 - p])


def effective_margin_of_step(step) -> float:
    """Ast M (PREREG_entity_search_generations.md par.4j): effektive Endmargin M*
    eines Records in Punkten aus Sicht des Ziehers p = step["player"].

    Quelle sind die GEKLEMMTEN `scores` (nie `scores_unclamped`): `determine_winner`
    vergleicht den geklemmten Stand (board.rs:329-331 `apply_score`, game.rs
    `determine_winner`), also hat nur diese Differenz das Vorzeichen des Siegs. Bei
    Gleichstand entscheidet der Startspielerstein; das sagt `winner`, darum
    M* = +1, wenn winner == p, sonst -1 (Breite 1 Punkt, Vorzeichen = Sieg ohne
    Sonderfall). NaN unter denselben Bedingungen wie `final_margin_of_step` (kein
    `scores`/`winner` oder `completed is False`), also genau dort, wo `wdl_outcome`
    den Sentinel -1 traegt.
    """
    if "scores" not in step or "winner" not in step:
        return float("nan")
    if step.get("completed", True) is False:
        return float("nan")
    p = int(step["player"])
    m = float(step["scores"][p]) - float(step["scores"][1 - p])
    if m == 0.0:
        return 1.0 if int(step["winner"]) == p else -1.0
    return m


def margin_now_of_step(step) -> float:
    """Ast M: verbuchte Margin m_now des Record-Zustands aus Sicht des Ziehers
    p = step["player"]: angezeigter Punktestand `players[p].score` minus
    `players[1-p].score` (`serialize.rs` `state_to_json`, Feld "score" = `p.score`,
    geklemmt). Alles andere (offene Strafleiste, Tiling der Runde, Kuenftiges,
    Endwertung) ist Rest (par.4j "Rest-Margin und Krueckenabbau").

    Mit `MOSAIC_MARGIN_NOW_BOOKED=1` (par.6c, offene Rundenabrechnung in den
    verbuchten Stand) kommt je Spieler der gebuchte Abzug der naechsten
    Rundenabrechnung dazu (Strafleiste, Startspielerstein, sicher unplatzierbare
    Reihen, OHNE Klemmung; Nutzer-Entscheid 2026-12-02). Die Regel rechnet AUSSCHLIESSLICH
    die Engine (`margin_booked.rs`, Wheel-Export
    `pending_settlement_deductions_from_json`); dieselben Abzuege stehen als Block
    im Flachvektor und werden im Graphen addiert (`Mosaic2DNet.margin_now_from_flat`)."""
    p = int(step["player"])
    players = step["state"]["players"]
    m = float(players[p]["score"]) - float(players[1 - p]["score"])
    from margin_booked_features import margin_booked_active, pending_settlement_deductions
    if margin_booked_active():
        d = pending_settlement_deductions(step["state"])
        m += float(d[p]) - float(d[1 - p])
    return m


def window_cache_key(data_dir="data", files=None, *, value_target_variant="default",
                     encoder="flat", conjunction_head=False,
                     moon_target_source=None, _legacy_full_paths=None) -> WindowCacheKey:
    """Der FENSTER-Cache-Schluessel: welcher Datensatz-Cache zu dieser
    Dateiliste und dieser Konfiguration gehoert.

    Herausgeloest aus `MosaicDataset.__init__` am 2026-08-28 (Schlachtplan A0
    Schritt 2c). Der Rumpf ist zeilenweise der bisherige -- die
    Zeichenketten-Verkettung unten ist der Schluessel JEDES vorhandenen Caches
    im `data/`-Ordner; jede Aenderung an ihr entwertet Bestand. Grund fuer den
    Auszug: der Schluessel muss OHNE Korpus-Ladung berechenbar sein, damit
    (a) `tools/build_cache_parallel.py` ihn dem zusammengefuegten Cache
    aufpraegen und (b) `--cache-file` ihn gegen die vorgelegte Datei pruefen
    kann. Vorher konnte man ihn nur bekommen, indem man den Cache baute.

    NICHT zu verwechseln mit `per_file_cache_key` (file_cache_key.py): der
    kennt bewusst KEINE Dateiliste und keinen Split, sonst haengt jeder
    Datei-Block wieder am Fenster (siehe build_cache_incremental.py-Kopf).
    """
    from config import INPUT_SIZE
    import hashlib

    # Cache-Datei basierend auf Dateiliste + INPUT_SIZE
    # TD_LAMBDA fehlte hier bisher im Hash (Retrain-Sweep-Audit,
    # 2026-07-22): der TD-Bootstrap-Blend wird in `val`/`points_val`
    # VOR dem Caching eingerechnet (siehe unten), ein Lambda-Sweep haette
    # also stillschweigend den Cache der ersten je Dateiliste gebauten
    # Lambda-Variante wiederverwendet und NICHTS gemessen. Jetzt Teil des
    # Keys, gleiche Stelle wie POLICY_TARGET_SHARPEN_EXPONENT.
    # value_target_variant (Task #84) genau dieselbe Falle: der rtv-
    # Override wird ebenfalls VOR dem Caching eingerechnet -- ohne diesen
    # String im Key wuerden "nortv"/"nortv_r1" stillschweigend den
    # "default"-Cache derselben Dateiliste wiederverwenden.
    files = sorted(files) if files is not None else sorted(glob.glob(os.path.join(data_dir, "*.pkl")))
    # `moon_target_source = None` heisst NICHT "label", sondern "frag die
    # Umgebung" -- dieselbe Quelle, die `MosaicDataset` benutzt
    # (`_moon_target_source_key()` liest MOSAIC_MOON_TARGET_SOURCE).
    #
    # WARUM DAS SO SEIN MUSS (Vorfall 2026-09-16): der Knopf war als Parameter
    # mit Default "label" gebaut, und von den sieben Aufrufern dieser Funktion
    # reichten ihn FUENF nicht durch -- darunter `window_train_split.py` und
    # `build_cache_incremental.py`. Ergebnis: der Arm v29-b04 bekam den
    # Fenster-Schluessel des Arms v29-b03 und hat dessen Monolithen
    # ueberschrieben, lautlos. Ein Default ist hier kein bequemer Vorgabewert,
    # sondern der Schluessel eines ANDEREN Datensatzes.
    #
    # Die anderen Datenknoepfe dieser Funktion (MOSAIC_CARRIER_MANIFEST,
    # MOSAIC_SPECIAL_PLANES_OFF, MOSAIC_DATA_EXCLUDE) kommen seit jeher aus der
    # Umgebung und haben genau dieses Problem deshalb nie gehabt. Ein Knopf,
    # den jeder Aufrufer einzeln durchreichen muss, ist eine Bringschuld an
    # sieben Stellen; ein Knopf aus der Umgebung ist eine Holschuld an einer.
    if moon_target_source is None:
        from file_cache_key import _moon_target_source_key
        moon_target_source = _moon_target_source_key()

    # MOSAIC_DATA_EXCLUDE (2026-08-07, Fenster-Pinning): Regex, der
    # Dateien VOR Key-Bildung und Training ausschliesst. Noetig, weil
    # data/ waehrend laufender Generierungen WAECHST (Vorfall: der
    # pi_ctrl_s3-Neustart glob-te frisch gelandete v19wdlann-Dateien
    # mit ein -> Cache-Voll-Neubau + kontaminiertes Kontroll-Fenster).
    # Der gefilterte Datei-Liste steckt via `str(files)` ohnehin im
    # Cache-Key -- gleicher Filter => gleicher Key => Cache-Hit.
    _excl = os.environ.get("MOSAIC_DATA_EXCLUDE")
    if _excl:
        _n0 = len(files)
        files = [f for f in files if not re.search(_excl, os.path.basename(f))]
        print(f"🔒 MOSAIC_DATA_EXCLUDE={_excl!r}: {_n0 - len(files)} von {_n0} Dateien ausgeschlossen.")
    # "+rounds_v1" (Task #15 B, 2026-07-28): der Cache fuehrt jetzt zusaetzlich
    # die Rundennummer je Sample mit (fuer rundenselektive Loss-Gewichtung,
    # z.B. --exclude-round5). Der Marker erzwingt einen einmaligen Rebuild
    # aller Alt-Caches, statt sie stillschweigend ohne das Feld zu laden.
    # "+enc2d_v1" (Task #11 Phase 2): NUR im 2D-Modus angehaengt, siehe
    # `encoder`-Doku oben -- der Flach-Modus-Key bleibt dadurch UNVERAENDERT,
    # bestehende Flach-Caches werden also nicht ungueltig.
    # Schema 17: Policy-Traeger-Manifest (v20-Zwei-Klassen-Fenster).
    # Fehlt die Datei -> None = Bestandsverhalten (alle Dateien tragen
    # Policy). Inhalt geht in den Cache-Key ein (anderer Traeger-Satz =
    # anderer Cache).
    # MOSAIC_CARRIER_MANIFEST (2026-08-08, v21-Uebergabe): Dateiname des
    # Traeger-Manifests, Default = v20-Bestand. Inhalt steckt via
    # policy_carrier_set ohnehin im Cache-Key.
    # `carrier_prefixes` (2026-08-08, v21-Fix): additives, OPTIONALES
    # Manifest-Feld -- Liste von Dateinamen-Praefixen, die (zusaetzlich
    # zum `policy_carrier_set`) als Traeger gelten. Ist das Feld
    # VORHANDEN (auch als leere Liste), schaltet `_is_policy_carrier`
    # den `bootstrap_native`-Kurzschluss ab (siehe Funktionskommentar
    # dort) -- notwendig, weil der Kurzschluss fuer v21 ALLE
    # `selfplay_v19wdl_*`-Dateien zu Traegern macht, obwohl nur ein
    # seed-bestimmter Teilsatz tragen soll. Fehlt das Feld (v20-Manifest,
    # kein Rebuild-Zwang): None -> Alt-Verhalten EXAKT erhalten.
    # Default LEER seit 2026-08-29 (Nutzer-Auftrag 2026-08-28, Merkliste 1e):
    # der alte Default zeigte auf die bewusst archivierte
    # policy_carrier_manifest_v20.json -- ein Default, der nach Bedeutung
    # aussieht, aber tot ist. Wer ein Traeger-Manifest will, setzt
    # MOSAIC_CARRIER_MANIFEST explizit. Verhaltensneutral im heutigen Baum
    # (die v20-Datei existiert nicht mehr, beide Wege enden bei "jede Datei
    # traegt Policy"); der Cache-Key haengt ohnehin am geladenen INHALT
    # (policy_carrier_set), nicht am Dateinamen.
    _carrier_manifest_name = os.environ.get("MOSAIC_CARRIER_MANIFEST", "")
    manifest_path = (os.path.join(data_dir, _carrier_manifest_name)
                     if _carrier_manifest_name else "")
    policy_carrier_set = None
    carrier_prefixes = None
    if _carrier_manifest_name and os.path.exists(manifest_path):
        with open(manifest_path, encoding="utf-8") as mf:
            _manifest = json.load(mf)
            policy_carrier_set = frozenset(_manifest["policy_carrier_files"])
            if "carrier_prefixes" in _manifest:
                carrier_prefixes = list(_manifest["carrier_prefixes"])
    elif _carrier_manifest_name:
        # Codepflege-Audit 2026-08-27, Befund 1: das Fehlen einer EXPLIZIT
        # gesetzten Datei ist ein stiller Semantik-Wechsel -- ohne Manifest
        # traegt JEDE Korpusdatei Policy. Gehoert ins Log, damit ein
        # versehentlich fehlendes/verschobenes Manifest nicht als Normalfall
        # durchgeht. (Ohne gesetztes MOSAIC_CARRIER_MANIFEST ist "jede Datei
        # traegt Policy" seit 2026-08-29 der dokumentierte Default -- kein
        # Hinweis noetig.)
        if manifest_path not in _CARRIER_MANIFEST_NOTICE_SHOWN:
            _CARRIER_MANIFEST_NOTICE_SHOWN.add(manifest_path)
            print(f"⚠️  MOSAIC_CARRIER_MANIFEST={_carrier_manifest_name} gesetzt, aber "
                  f"{manifest_path} nicht gefunden -- Rueckfall: jede Datei traegt Policy",
                  flush=True)

    # Dateiliste im Schluessel als DATEINAMEN, nicht als volle Pfade (Nutzer 2026-12-03, zweite Maschine:
    # derselbe Monolith bekam dort unter C:\... einen anderen Namen als hier unter D:\...). Reihenfolge bleibt
    # die der Liste (sortiert nach vollem Pfad), damit zwei Ordner mit anderer Sortierfolge (extra_data_dir)
    # NICHT denselben Schluessel treffen: die Zeilenfolge im Cache haengt an dieser Reihenfolge. Die Block-
    # Schluessel (`file_cache_key.per_file_cache_key`) waren schon immer dateinamenbasiert. Alt-Caches:
    # `tools/migrate_cache_key_to_names.py` (prueft den alten Schluessel, praegt den neuen auf, benennt um).
    key_files = list(files) if _legacy_full_paths else [os.path.basename(f) for f in files]
    cache_key_material = (
        str(key_files) + str(INPUT_SIZE) + str(NUM_ACTIONS) + str(VALUE_SCHEMA_VERSION)
        + str(POLICY_TARGET_SHARPEN_EXPONENT) + str(TD_LAMBDA) + str(value_target_variant)
        + "+rounds_v1+own_v1"
        # "+bsnative_default_v1" (2026-08-27, PREREG_heuristic_v2_long_rows.md
        # par.3b.3 Punkt 3): der bootstrap_native-Status ist eine
        # ZIELDEFINITION je Datei -- er entscheidet, ob `values_wdl` den
        # rohen oder den Platt-entstauchten Bootstrap eingeblendet
        # bekommt, und das passiert VOR dem Caching (gleiche Falle wie
        # TD_LAMBDA und value_target_variant oben). Die Umkehr auf
        # "nativ ist Default" aendert diesen Status fuer JEDE Datei
        # ausserhalb von LEGACY_STRETCHED_PREFIXES; ohne diesen Marker
        # wuerde ein v22-Lauf still den Bestandscache mit den
        # ENTSTAUCHTEN hv2-Zielen weiterbenutzen. Die Blockliste steht
        # mit im Marker, damit auch eine spaetere Aenderung an IHR den
        # Cache entwertet.
        + "+bsnative_default_v1:" + ",".join(sorted(LEGACY_STRETCHED_PREFIXES))
    )
    # MOSAIC_SPECIAL_PLANES_OFF (2026-09-14, PREREG_v29_window.md par.9):
    # der Ablations-Schalter steckt im BLOCK-Schluessel
    # (`file_cache_key.py::_special_planes_off_key`), aber bis hierher NICHT
    # im Fenster-Schluessel. Folge in v29: b02 (Schalter AN) und b03
    # (Schalter AUS) hatten dieselbe Dateiliste und damit denselben
    # Monolith-Namen -- b03 hat b02s Monolithen ueberschrieben. Die
    # Ergebnisse der Generation sind unbeschaedigt (die Bloecke trugen den
    # richtigen Inhalt, und b02 war fertig trainiert, bevor b03 baute), aber
    # eine Wiederholung in anderer Reihenfolge waere STILL falsch gewesen:
    # der zweite Lauf haette den Monolithen des ersten geladen.
    #
    # Nur ANHAENGEN, wenn der Schalter AN ist -- genau wie "+carriers:" unten
    # und aus demselben Grund: der Default-Fall (Schalter aus) behaelt seinen
    # Schluessel, kein einziger Bestandscache wird entwertet.
    if _special_planes_off_key():
        cache_key_material += "+specialoff_v1"
    # `moon_target_source` (2026-09-16, PREREG_moon_stack_order.md par.12.1, Arm
    # v29-b04): bei "played" kommt das Ziel des moon-Kopfs aus der
    # Suchverteilung statt aus dem No-Op-Label -- das sind ANDERE Werte in
    # `moon_order_targets`, also ein anderer Datensatz. Ohne diesen Marker
    # bekaemen b03 und b04 denselben Monolith-NAMEN bei verschiedenem Inhalt;
    # genau der Fehler, der 2026-09-14 b02s Monolithen gekostet hat.
    #
    # Nur ANHAENGEN, wenn er vom Default abweicht -- der Bestand behaelt seinen
    # Schluessel, kein vorhandener Cache wird entwertet.
    if moon_target_source != "label":
        cache_key_material += f"+moontarget_{moon_target_source}_v1"
    # PREREG_start_dome_choice.md par.9c (2026-09-12): die Aenderung der
    # `pol_w`-Regel (Start-Records mit `start_by_search: true` bekommen
    # Gewicht 1) bekommt BEWUSST KEINE eigene Key-Komponente -- und das ist
    # begruendet, nicht vergessen:
    #
    #  * `str(files)` steht bereits im Schluesselmaterial. Das Feld
    #    `start_by_search` schreibt AUSSCHLIESSLICH der neue Erzeugungspfad
    #    (self_play.rs::start_placement_step bei Knopf 1), es kann also nur in
    #    Dateien stehen, die es vor dem 2026-09-12 noch nicht gab. Jedes
    #    Fenster mit solchen Dateien hat damit zwangslaeufig einen
    #    Schluessel, den es noch nie gab -- ein Alt-Cache ist nicht
    #    erreichbar.
    #  * Fuer jedes Fenster OHNE solche Dateien ist die neue Regel
    #    wirkungslos (`step.get(...)` -> None), der Cache also korrekt
    #    wiederverwendbar. Eine unbedingte Komponente wuerde JEDEN
    #    vorhandenen Cache entwerten, ohne dass sich sein Inhalt aendert.
    #
    # WAS DAS NICHT DECKT (Wiedervorlage): wird die Regel spaeter GEAENDERT
    # (anderes Gewicht, andere Bedingung), trifft derselbe Dateisatz danach
    # denselben Schluessel -- dann ist eine Komponente
    # ("+startsearch_polw_v2") PFLICHT, genau wie bei "+bsnative_default_v1".
    if policy_carrier_set is not None:
        cache_key_material += "+carriers:" + ",".join(sorted(policy_carrier_set))
    if carrier_prefixes is not None:
        # Eigene Komponente (nicht Teil von "+carriers:"): sonst wuerden
        # zwei Manifeste mit identischem policy_carrier_set aber
        # unterschiedlichen carrier_prefixes denselben Cache treffen
        # (Fenster-Kollision, siehe Auftrag Punkt 3).
        cache_key_material += "+carrier_prefixes:" + ",".join(sorted(carrier_prefixes))
    if encoder == "2d":
        # "+enc2d_v2" (2026-08-27, PREREG_special_tile_yield.md par.4a):
        # NUM_PLANES_CHANNELS 77 -> 79 UND ein neues Packlayout
        # (`_pack_planes`: 419 statt 347 Byte je Zeile). Der Marker MUSS
        # mitziehen -- die Kanalzahl steckt in KEINER anderen
        # Key-Komponente (geprueft 2026-08-27: `cache_key_material` fuehrt
        # INPUT_SIZE, aber nicht NUM_PLANES_CHANNELS). Ohne den Bump
        # traefe ein 79er-Lauf den 77er-Bestandscache.
        cache_key_material += "+enc2d_v2"
    # Konjunktions-Erweiterung (2026-08-10): die 25 Zusatzlabels je Spieler
    # haengen HINTEN an den `ownership`-Vektor. Eigener Suffix, NUR wenn
    # aktiv -- Muster "+enc2d_v1". Bewusst KEIN VALUE_SCHEMA_VERSION-Bump:
    # die Konjunktionen sind ein optionales Zusatzfeld, ein Bump wuerde den
    # vorhandenen v21-Cache ohne Not entwerten. Der Suffix verhindert
    # zugleich das stille Wiederverwenden eines Alt-Caches, dessen
    # `ownership`-Dataset nur OWNERSHIP_TARGETS breit ist (das Ziel waere
    # dann vollstaendig maskiert und der Kopf lernte nichts -- ohne
    # Fehlermeldung).
    if conjunction_head:
        cache_key_material += "+conj_v2"
        if reach_target_k1_active():
            # Eigener Cache, sonst wuerden alte Realisierungs-Labels still
            # weiterverwendet (Muster wie "+enc2d_v1").
            cache_key_material += f"+reachk1_r{REACH_K1_MIN_ROUND}_v1"
            if reach_buffer_mode():
                # Arm P (par.12): eigener Zusatz-Key, sonst wuerden
                # boolesche Runde-1-2-Labels aus einem Alt-Cache (reine
                # k1-Variante) still weiterverwendet.
                cache_key_material += f"+reachbuf_cap{REACH_BUF_CAP}_v1"
    # Bitpacking (RAM-Optimierung v21, PREREG_v21_window.md "RAM-
    # Voraussetzung"): planes/masks werden ab jetzt STANDARDMAESSIG
    # bitgepackt gespeichert (siehe `_pack_bits`-Kommentar oben) --
    # eigener Suffix erzwingt einen Rebuild ALLER Alt-Caches (flat UND
    # 2d, masks sind in beiden Modi betroffen), kein stilles
    # Fehlinterpretieren des alten unkomprimierten Formats. Escape-Hatch
    # MOSAIC_CACHE_NOPACK=1 (Muster wie MOSAIC_CACHE_F32) erzwingt exakt
    # das alte Format -- eigener Suffix, damit die beiden Formate nie
    # denselben Cache-Key treffen (falls die Bitpack-Validierung mal
    # durchfaellt und zurueckgeschaltet werden muss).
    cache_nopack = os.environ.get("MOSAIC_CACHE_NOPACK") == "1"
    cache_key_material += "+nopack_v1" if cache_nopack else "+bitpack_v1"
    if _IGNORE_PTV:
        cache_key_material += "+ignore_ptv_v1"
    # KEINE Key-Komponente fuer die Rueckgabe-Streuungs-Maske (geprueft und
    # verworfen 2026-09-19). Sie waere unbedingt und wuerde damit JEDEN
    # vorhandenen Cache entwerten -- genau davor warnt
    # `test_switch_off_keeps_the_legacy_key`. Sie ist auch nicht noetig: die
    # Maske ist kein KNOPF, den man um- und abschalten kann, sondern gilt immer,
    # sobald ein Record `return_order_randomized` traegt. Und ein Korpus MIT dem
    # Feld hat ohnehin eigene Dateinamen, also ueber die Dateiliste schon einen
    # eigenen Schluessel. Die Kollision, gegen die
    # `feedback_feature_knob_belongs_in_both_cache_keys` gebaut ist (derselbe
    # Korpus, zwei Lesarten), kann hier nicht entstehen: das Feld existiert erst
    # ab dem 2026-09-19, ein davor gebauter Monolith kann es nicht enthalten.
    # MOSAIC_CACHE_F32 (Befund 2026-08-26): der Knopf entscheidet ueber den
    # gespeicherten dtype von states/policies (float32 statt float16, siehe
    # `_f` weiter unten) und der Kommentar dort sagt selbst "NICHT
    # bit-identisch" -- er stand aber in KEINER Key-Komponente. Ein Lauf
    # mit dem Notausstieg traf damit den vorhandenen float16-Cache und der
    # Knopf blieb still wirkungslos, also genau die Fehlerklasse, gegen die
    # "+nopack_v1"/"+ignore_ptv_v1" gebaut sind. NUR bei gesetztem Knopf
    # angehaengt: der Default-Key (float16) bleibt unveraendert, kein
    # Bestands-Cache verfaellt.
    if _cache_f32_active():
        cache_key_material += "+f32_v1"
    # Arm K (par.3b.3): die Summen-Normierung wird VOR dem Caching in
    # `values_wdl` eingerechnet -- dieselbe Falle wie TD_LAMBDA,
    # value_target_variant und bsnative_default. Die Key-Komponente ist in der
    # Registrierung ausdruecklich PFLICHT; NUR bei aktivem Knopf angehaengt,
    # damit kein Bestands-Cache verfaellt.
    _bs_coherence = _bootstrap_coherence_mode()
    if _bs_coherence != "off":
        cache_key_material += "+bscoh_" + _bs_coherence + "_v1"
    # Merkmals-FORMEL und Merkmals-QUELLE (2026-09-17, Nutzer-Entscheid Weg (1)
    # aus PREREG_rust_data_layer.md par.9a). Beide Teile stehen auch im
    # BLOCK-Schluessel (`file_cache_key.py`) -- der Block traegt die Planes, das
    # Fenster den Monolithen, und ein Knopf, der nur in einem von beiden steht,
    # ist genau der Fehler vom 2026-09-14 (b03 trainierte mit, validierte ohne
    # die Spezialfeld-Kanaele; `feedback_feature_knob_belongs_in_both_cache_keys`).
    #
    # UNBEDINGT angehaengt, anders als "+specialoff_v1"/"+moontarget_*" oben: die
    # Version markiert eine Formel-Aenderung, die JEDEN Cache betrifft, der
    # gespeicherte `cell_reachable_mask`-/`col_f_max`-Werte aus Records von vor
    # dem 2026-09-12 traegt. Gewollte Folge: alle vorhandenen Monolithen sind
    # unter dem neuen Schluessel nicht mehr adressierbar (Neubau faellt mit dem
    # INPUT_SIZE-Wechsel fuer den Arm v29-b07 ohnehin an).
    #
    # `MOSAIC_FEATURES_FROM_RUST` kommt aus der UMGEBUNG, nicht als Parameter --
    # Holschuld an einer Stelle statt Bringschuld an sieben
    # (`tools/tests/test_cache_key_knobs_are_env_coupled.py`). Die alte
    # Begruendung "nicht im Schluessel, weil beide Bauer bit-identisch sind"
    # (docs/knobs.md) gilt auf Alt-Records seit dem 2026-09-12 nicht mehr.
    from config import FEATURE_FORMULA_VERSION
    from file_cache_key import _features_from_rust_key
    cache_key_material += "+featfmt_" + str(FEATURE_FORMULA_VERSION)
    cache_key_material += ("+featsrc_rust" if _features_from_rust_key()
                           else "+featsrc_record")
    # E2-Arm (PREREG_evaluator_pretests.md par.4, PREREG_v34_window.md par.3):
    # Zusatzfeld `final_margin` (rohe Endmarge aus Sicht des Ziehers). Steht
    # auch im BLOCK-Schluessel (`file_cache_key._final_margin_key`), denn der
    # Block traegt das Feld. Nur ANHAENGEN, wenn gesetzt -- der Bestand behaelt
    # seinen Schluessel, kein vorhandener Monolith verfaellt.
    from file_cache_key import _final_margin_key
    if _final_margin_key():
        cache_key_material += "+finalmargin_v1"
    # Ast M (PREREG_entity_search_generations.md par.4j, M0): Zusatzfelder
    # `margin_eff_final`/`margin_now`. Steht auch im BLOCK-Schluessel
    # (`file_cache_key._margin_dist_key`). Nur ANHAENGEN, wenn gesetzt.
    from file_cache_key import _margin_dist_key
    if _margin_dist_key():
        cache_key_material += "+margindist_v1"
    # g3 Faktor C: Zusatzfelder `root_margin_mean`/`root_margin_sq_mean` (Momente der Suche an
    # der Wurzel). Steht auch im BLOCK-Schluessel (`file_cache_key._root_margin_moments_key`).
    # Nur ANHAENGEN, wenn gesetzt.
    from file_cache_key import _root_margin_moments_key
    if _root_margin_moments_key():
        cache_key_material += "+rootmarginmoments_v1"
    # E4-Arm (PREREG_v34_window.md par.3): Angebots-Bedarfs-Block, 48 Werte hinter
    # dem 888er-Basisvektor. Steht auch im BLOCK-Schluessel
    # (`file_cache_key._supply_demand_key`), denn der Block traegt den Flachvektor.
    # Nur ANHAENGEN, wenn gesetzt -- der Bestand behaelt seinen Schluessel
    # (Stolperdraht `KEY_WITH_SWITCH_OFF` in test_window_cache_key_planes_ablation.py).
    from file_cache_key import _supply_demand_key
    if _supply_demand_key():
        cache_key_material += "+supplydemand_v1"
    # Ast C (PREREG_entity_search_generations.md par.4m): Chip-Gedaechtnis, 30 Werte
    # ganz hinten im Flachvektor. Steht auch im BLOCK-Schluessel
    # (`file_cache_key._chip_memory_key`). Nur ANHAENGEN, wenn gesetzt.
    from file_cache_key import _chip_memory_key
    if _chip_memory_key():
        cache_key_material += "+chipmemory_v1"
    # par.6c: offene Rundenabrechnung, 2 Werte ganz hinten im Flachvektor UND
    # `margin_now` mit Buchung. Steht auch im BLOCK-Schluessel
    # (`file_cache_key._margin_booked_key`). Nur ANHAENGEN, wenn gesetzt.
    from file_cache_key import _margin_booked_key
    if _margin_booked_key():
        cache_key_material += "+marginbooked_v1"
    # Klasse S/W (PREREG_asymmetric_selfplay.md par.3/par.3a): Policy-Masken der
    # asymmetrischen Records (`asymmetric_policy_masked`). Stehen auch im
    # BLOCK-Schluessel (`file_cache_key._aggr_own_q_eps_key`,
    # `file_cache_key._mask_dice_trigger_key`), denn der Block traegt
    # `policy_weights`. Nur ANHAENGEN, wenn gesetzt -- der Bestand behaelt seinen
    # Schluessel.
    from file_cache_key import _aggr_own_q_eps_key, _mask_dice_trigger_key
    _aggr_eps = _aggr_own_q_eps_key()
    if _aggr_eps is not None:
        cache_key_material += "+aggrownq_eps" + _aggr_eps + "_v1"
    if _mask_dice_trigger_key():
        cache_key_material += "+maskdicetrigger_v1"
    # S1 des Netz-Tilings (PREREG_entity_net_tiling.md par.4i-b Punkt 3): Policy-Ziel
    # (Zell-ID, Maske, pol_w) auf den S0-Platzierungsschritten und den S2-Records
    # (par.4i, volle Zell-Verteilung) der Tiling-Records. Steht
    # auch im BLOCK-Schluessel (`file_cache_key._tiling_cell_policy_key`), denn der Block
    # traegt `policies`/`masks`/`policy_weights`. Nur ANHAENGEN, wenn gesetzt.
    from file_cache_key import _tiling_cell_policy_key
    if _tiling_cell_policy_key():
        cache_key_material += "+tilingcellpolicy_v1"
    # S4-Eingangsvariante (PREREG_entity_net_tiling.md par.4i-f): Flachvektor ohne die
    # 92 Loeser-Werte. Steht auch im BLOCK-Schluessel (`file_cache_key._no_solver_inputs_key`).
    # Nur ANHAENGEN, wenn gesetzt.
    from file_cache_key import _no_solver_inputs_key
    if _no_solver_inputs_key():
        cache_key_material += "+nosolverinputs_v1"
    # par.5d (Eroeffnungs-Wuerfel): Wertmaske der Wuerfelphase, Zusatzfeld
    # `value_weights`. Steht auch im BLOCK-Schluessel
    # (`file_cache_key._mask_dice_phase_value_key`). Nur ANHAENGEN, wenn gesetzt.
    from file_cache_key import _mask_dice_phase_value_key
    if _mask_dice_phase_value_key():
        cache_key_material += "+maskdicephasevalue_v1"
    # par.12a (PREREG_v35_window.md, Arm v35-b03): Bootstrap-Quelle im WDL-Ziel
    # aus der echten Trajektorie (`trajectory_bootstrap`). Steht auch im
    # BLOCK-Schluessel (`file_cache_key._bootstrap_trajectory_horizon_key`),
    # denn der Block traegt `values_wdl`. Nur ANHAENGEN, wenn gesetzt.
    # par.19.3/par.19.5 (Arme v35-b13/b15): Zusatz `_mix<m>` bzw. `_conf<s>` vor
    # "_v1" (`file_cache_key._bootstrap_trajectory_suffix_key`, auch im
    # BLOCK-Schluessel); ohne diese Knoepfe leer, der b03-Marker bleibt.
    from file_cache_key import (_bootstrap_trajectory_horizon_key,
                                _bootstrap_trajectory_suffix_key)
    _traj_horizon = _bootstrap_trajectory_horizon_key()
    if _traj_horizon is not None:
        cache_key_material += ("+bootstraptraj_h" + str(_traj_horizon)
                               + _bootstrap_trajectory_suffix_key() + "_v1")
    # par.19.1/par.19.2 (Arme v35-b11/b12): lambda-Mittel ueber den echten Pfad;
    # steht auch im BLOCK-Schluessel (`file_cache_key._bootstrap_trajectory_lambda_key`).
    from file_cache_key import _bootstrap_trajectory_lambda_key
    _traj_lambda = _bootstrap_trajectory_lambda_key()
    if _traj_lambda is not None:
        cache_key_material += "+bootstraptrajlambda_" + _traj_lambda + "_v1"
    # par.14 (Arm v35-b04): Margen-Bootstrap, Skala b im Marker; steht auch im
    # BLOCK-Schluessel (`file_cache_key._bootstrap_margin_scale_key`).
    from file_cache_key import _bootstrap_margin_scale_key
    _margin_scale = _bootstrap_margin_scale_key()
    if _margin_scale is not None:
        cache_key_material += "+bootstrapmargin_b" + _margin_scale + "_v1"
    # par.19.4 (Arm v35-b14): MOSAIC_TD_LAMBDA. str(TD_LAMBDA) steht oben schon im
    # Material; der Marker kommt nur bei Abweichung vom Bestand 0.5 dazu (auch im
    # BLOCK-Schluessel, `file_cache_key.td_lambda_marker`).
    from file_cache_key import td_lambda_marker
    _td_marker = td_lambda_marker(TD_LAMBDA)
    if _td_marker is not None:
        cache_key_material += "+" + _td_marker + "_v1"
    digest = hashlib.md5(cache_key_material.encode()).hexdigest()
    return WindowCacheKey(files=files, policy_carrier_set=policy_carrier_set,
                          carrier_prefixes=carrier_prefixes, cache_nopack=cache_nopack,
                          key=digest[:12], key_full=digest, material=cache_key_material)


def mosaic_env_fingerprint() -> str:
    """Alle `MOSAIC_*`-Variablen der Umgebung als sortierte Zeichenkette.

    KEINE kuratierte Liste: was gesetzt ist, wird aufgenommen. Damit faengt der
    Fingerabdruck auch einen Knopf, an den beim Bau des Cache-Schluessels
    niemand gedacht hat -- genau der Fall, der 2026-09-14 b02s Monolithen
    gekostet hat (`MOSAIC_SPECIAL_PLANES_OFF` stand nur im Block-Schluessel).

    Bewusst ALLE Variablen, nicht nur die datenrelevanten: eine Auswahl waere
    wieder eine Liste, die jemand pflegen muesste. Der Preis ist, dass auch
    harmlose Unterschiede auffallen -- deshalb ist das Ergebnis eine WARNUNG
    mit Diff und kein Abbruch (`verify_cache_file` entscheidet).

    Werte werden mitgenommen, nicht nur Namen: `MOSAIC_MOON_TARGET_SOURCE=played`
    und `=label` sind verschiedene Datensaetze.
    """
    import os
    paare = sorted((k, v) for k, v in os.environ.items() if k.startswith("MOSAIC_"))
    return ";".join(f"{k}={v}" for k, v in paare)


def stamp_cache_key_attrs(hf, wk: WindowCacheKey) -> None:
    """Praegt einem offenen (schreibbaren) HDF5-Cache seinen Fenster-Schluessel
    als DATEI-Attribute auf. Gegenstueck: `verify_cache_file`.

    Bewusst NUR Schluessel plus ein paar Diagnosefelder, NICHT das
    Schluesselmaterial selbst: `str(files)` ist beim vollen Korpus sechsstellig
    lang und HDF5-Attribute sind auf 64 KB begrenzt -- ein Attribut, das ab
    einer bestimmten Korpusgroesse stillschweigend nicht mehr passt, waere
    genau der Fehler, den der Waechter verhindern soll."""
    hf.attrs[CACHE_KEY_ATTR] = wk.key
    hf.attrs[CACHE_KEY_FULL_ATTR] = wk.key_full
    hf.attrs["mosaic_cache_key_attrs_version"] = CACHE_KEY_ATTRS_VERSION
    hf.attrs["mosaic_files_n"] = len(wk.files)
    # Diagnose: erste/letzte Datei des Fensters. Bei einem Schluessel-Streit
    # ist "welche Dateiliste war das?" die erste Frage, und die Dateiliste
    # selbst passt nicht ins Attribut (s.o.).
    hf.attrs["mosaic_files_first"] = os.path.basename(wk.files[0]) if wk.files else ""
    hf.attrs["mosaic_files_last"] = os.path.basename(wk.files[-1]) if wk.files else ""
    # Umgebungs-Fingerabdruck (2026-09-16): SELBST ERHOBEN, nicht kuratiert.
    # Beim Laden wird er gegen die dann geltende Umgebung gehalten; ein
    # Unterschied ist die erste Spur, wenn zwei Laeufe denselben Schluessel
    # bekommen, aber verschiedene Daten meinen. 64-KB-Attributgrenze: die
    # MOSAIC_*-Variablen sind kurz, anders als `str(files)`.
    _fp = mosaic_env_fingerprint()
    hf.attrs["mosaic_env_fingerprint"] = _fp[:60000]


def verify_cache_file(path: str, wk: WindowCacheKey, *, label: str = "--cache-file") -> dict:
    """Waechter fuer `--cache-file`: passt der vorgelegte Cache zum AKTUELL
    gerechneten Fenster-Schluessel?

    HARTER Abbruch in allen drei Zweifelsfaellen -- Datei fehlt, Datei traegt
    keinen Schluessel, Schluessel weicht ab. Ein Cache OHNE hinterlegten
    Schluessel wird ABGELEHNT, nicht durchgewunken: sein Fenster ist von aussen
    nicht feststellbar, und "wird schon passen" ist bei einem Voll-Cache
    (ALLE `data/*.pkl`) gegen ein per Val-Split/MOSAIC_DATA_EXCLUDE
    eingeschraenktes Fenster genau der stille Obermengen-Fehler aus dem
    Auftrag. Nachruesten: `tools/stamp_cache_key.py`.

    `label` benennt nur den ANLASS in den Meldungen. Seit dem 2026-09-16 ruft
    auch der NAMENSPFAD hier herein (Cache ueber den errechneten Schluessel
    gefunden, siehe `MosaicDataset.__init__`); dort waere "--cache-file" eine
    Falschauskunft, denn die Option war gar nicht gesetzt. Default unveraendert,
    die Ausgabe des `--cache-file`-Pfades bleibt damit dieselbe.

    Gibt den Protokollblock zurueck, der ins Trainings-Manifest wandert."""
    import h5py
    if not os.path.exists(path):
        raise SystemExit(
            f"❌ {label}: '{path}' existiert nicht.\n"
            f"   Kein stiller Rueckfall auf den Selbstbau -- der kostet Stunden und "
            f"waere hier nicht gewollt.\n"
            f"   Erwarteter Fenster-Schluessel: {wk.key} ({len(wk.files)} Dateien).")
    try:
        with h5py.File(path, "r") as hf:
            attrs = dict(hf.attrs)
            keys = set(hf.keys())
            n_rows = hf["values"].shape[0] if "values" in hf else None
    except OSError as e:
        raise SystemExit(
            f"❌ {label}: '{path}' ist nicht als HDF5 lesbar ({e!r}).\n"
            f"   Datei unvollstaendig geschrieben oder beschaedigt -- neu bauen.")
    # Mindestbestand: die Felder, die der Ladeweg unten OHNE Fallback liest.
    # Fehlt eines, waere die Folge ein nackter KeyError mitten im Laden statt
    # einer Aussage darueber, was mit der Datei nicht stimmt (haeufigster Fall:
    # abgebrochenes Zusammenfuegen).
    _required = {"states", "policies", "values", "moon_order_targets"}
    _missing = sorted(_required - keys)
    if _missing or not ({"masks", "masks_packed"} & keys):
        raise SystemExit(
            f"❌ {label}: '{path}' ist unvollstaendig.\n"
            f"   Fehlende Datasets: {_missing or '-'}"
            f"{'' if ({'masks','masks_packed'} & keys) else ', masks/masks_packed'}\n"
            f"   Vorhanden: {sorted(keys)}\n"
            f"   Vermutlich ein abgebrochener Bau/Merge -- neu bauen.")
    if CACHE_KEY_FULL_ATTR not in attrs and CACHE_KEY_ATTR not in attrs:
        raise SystemExit(
            f"❌ {label}: '{path}' traegt KEINEN Fenster-Schluessel "
            f"(Attribut '{CACHE_KEY_ATTR}' fehlt) -- ABGELEHNT.\n"
            f"   Vor dem 2026-08-28 gebaute Caches haben das Attribut nicht. Entweder\n"
            f"     python -X utf8 -u tools/stamp_cache_key.py --cache-file {path} ...\n"
            f"   (praegt den neu gerechneten Schluessel auf, ohne den Cache neu zu bauen)\n"
            f"   oder einmal neu bauen.\n"
            f"   Erwarteter Fenster-Schluessel: {wk.key} ({len(wk.files)} Dateien).")
    # Vergleich auf dem VOLLEN Digest, wenn vorhanden: die 12 Hexziffern des
    # Dateinamens sind fuer die Cache-WAHL gut genug (dort entscheidet die
    # Existenz einer Datei), fuer einen Waechter ist der volle Digest gratis.
    # `_text`: h5py 3.x liefert Zeichenketten-Attribute als `str`, aeltere
    # Schreiber koennen `bytes` hinterlassen haben -- ein Waechter, der an
    # b"abc" != "abc" scheitert, waere ein Fehlalarm, und Fehlalarme schalten
    # Waechter ab.
    def _text(v):
        return v.decode("utf-8") if isinstance(v, bytes) else (None if v is None else str(v))
    have_full = _text(attrs.get(CACHE_KEY_FULL_ATTR))
    have_short = _text(attrs.get(CACHE_KEY_ATTR))
    ok = (have_full == wk.key_full) if have_full is not None else (have_short == wk.key)
    if not ok:
        raise SystemExit(
            f"❌ {label}: Schluessel-Abweichung -- ABBRUCH.\n"
            f"   Datei      : {path}\n"
            f"   in Datei   : {have_short} (voll: {have_full})\n"
            f"   erwartet   : {wk.key} (voll: {wk.key_full})\n"
            f"   Fenster jetzt: {len(wk.files)} Dateien, in der Datei: "
            f"{attrs.get('mosaic_files_n')} "
            f"({attrs.get('mosaic_files_first')} .. {attrs.get('mosaic_files_last')})\n"
            f"   Haeufigste Ursache: der Cache wurde ueber ALLE data/*.pkl gebaut, "
            f"trainiert wird aber ein Val-Split-Fenster (--val-frac > 0), ein "
            f"--train-file-limit oder ein per MOSAIC_DATA_EXCLUDE eingeschraenktes "
            f"Fenster. Dann ist der Cache eine OBERMENGE und darf nicht benutzt werden.\n"
            f"   Weitere Ursachen: anderer --encoder, andere --value-target-variant, "
            f"--conjunction-head, anderes Traeger-Manifest, MOSAIC_CACHE_NOPACK/"
            f"MOSAIC_CACHE_F32/MOSAIC_IGNORE_POLICY_TARGET_VALID.\n"
            f"   Ebenfalls moeglich, und im Baum belegt: der DATEINAME luegt. Der "
            f"Fenster-Schluessel haengt an der PFADFORM der Dateiliste (docs/pitfalls.md, "
            f"'Pfadform der Dateiliste'), ein Datensatz kann deshalb unter einem fremden "
            f"Namen liegen.\n"
            f"   Diagnose ueber ALLE Monolithen (Name gegen Inhalt, Besitzer, Waisen):\n"
            f"     python -X utf8 -u tools/cache_doctor.py")
    # Umgebungs-Fingerabdruck (2026-09-16): SELBST ERHOBEN, keine kuratierte Liste.
    # Weicht er ab, hat der Cache unter anderen MOSAIC_*-Variablen gebaut als dieser
    # Lauf sie setzt. Das ist nicht automatisch falsch -- viele beruehren die Daten
    # nicht -- aber es ist die erste Spur, wenn zwei Laeufe denselben Schluessel
    # bekommen und verschiedene Daten meinen. Deshalb WARNUNG mit Diff, kein
    # Abbruch: ein Abbruch bei jeder harmlosen Abweichung erzieht zum Abschalten
    # (`feedback_gate_that_is_bypassed_teaches_bypassing`).
    _cached = attrs.get("mosaic_env_fingerprint")
    if _cached:
        _current = mosaic_env_fingerprint()
        if _cached != _current:
            _a = dict(x.split("=", 1) for x in str(_cached).split(";") if "=" in x)
            _n = dict(x.split("=", 1) for x in _current.split(";") if "=" in x)
            _diff = [f"{k}: Cache={_a.get(k, '<nicht gesetzt>')!r} jetzt={_n.get(k, '<nicht gesetzt>')!r}"
                     for k in sorted(set(_a) | set(_n)) if _a.get(k) != _n.get(k)]
            if _diff:
                print("⚠️  Cache-Umgebung weicht ab (MOSAIC_*-Fingerabdruck):")
                for _line in _diff[:12]:
                    print(f"      {_line}")
                print("      Wenn eine davon die DATEN veraendert, gehoert sie in den "
                      "Cache-Schluessel -- sonst teilen sich zwei Datensaetze einen Namen.")

    return {
        "cache_file": path,
        "cache_key": wk.key,
        "cache_key_full": wk.key_full,
        "files_n": len(wk.files),
        "rows": int(n_rows) if n_rows is not None else None,
        "attrs_version": int(attrs.get("mosaic_cache_key_attrs_version", 0)),
    }


class MosaicDataset(Dataset):
    def __init__(self, data_dir="data", files=None, value_target_variant="default", encoder="flat",
                 conjunction_head=False, cache_path_override=None, cache_file=None,
                 moon_target_source=None):
        """`files`: optionale explizite Dateiliste (z.B. ein Train- oder
        Val-Split desselben `data_dir`) -- ohne Angabe werden wie bisher ALLE
        `*.pkl` im Ordner geladen. Der Cache-Key haengt von der tatsaechlich
        uebergebenen Liste ab, Train- und Val-Split bekommen also automatisch
        getrennte HDF5-Caches im selben Ordner.

        `cache_file`: vorab gebauter Fenster-Cache (siehe
        `tools/build_cache_parallel.py`). Statt den Cache hier seriell zu bauen
        wird DIESE Datei geladen -- aber nur, wenn ihr hinterlegter
        Fenster-Schluessel zum aktuell gerechneten passt (`verify_cache_file`,
        harter Abbruch sonst). Default None = Bestandsverhalten, der Cache wird
        wie bisher unter `data/.cache_<key>.h5` gesucht und notfalls gebaut.

        `value_target_variant`: siehe VALUE_TARGET_VARIANTS oben (Task #84,
        rtv-Ablation Phase 1) -- steuert, ob/wo der rtv-Override beim
        Target-Bau ignoriert wird. Standard "default" reproduziert exakt das
        Bestandsverhalten.

        `encoder`: Task #11 Phase 2. "flat" (Standard) ist bzgl. `states`/
        `policies`/etc. Bestandsverhalten -- ABER `masks` ist seit der
        Bitpacking-Aenderung (RAM-Optimierung v21, s.u.) NICHT mehr
        byte-identisch zum Vor-v21-Verhalten (Cache-Key/-Inhalt/
        `__getitem__`-Tupel-INHALT aendert sich; die Tupel-FORM/-POSITION
        bleibt gleich). "2d" ergaenzt ein zusaetzliches `planes`-HDF5-Dataset
        ([N,NUM_PLANES_CHANNELS,6,6], `neural_net.py::state_to_planes`) NEBEN
        den bestehenden Datasets -- der Cache-Key bekommt dafuer den Suffix
        "+enc2d_v2" (siehe archive/design_2d_encoder.md Abschnitt 7), ein
        Flach-Cache derselben Dateiliste bleibt davon unberuehrt (eigener
        Dateiname). Speicherformat uint8 statt float32: die ersten
        `NUM_BINARY_PLANES_CHANNELS` Kanaele sind binaer (One-Hot-Belegung +
        0/1-Geometriemasken, siehe design_2d_encoder.md Abschnitt 3/4), die
        zwei Spezialfeld-Kanaele dahinter tragen kleine ganze Zahlen
        (Ertrag 1..6, Abstand 0..3).

        BITPACKING (RAM-Optimierung v21, 2026-08-07, PREREG_v21_window.md
        "RAM-Voraussetzung"): sowohl `masks` (406 Bit/Sample) als auch
        `planes` (NUR "2d") STANDARDMAESSIG gepackt im Cache (siehe
        `_pack_bits`/`_pack_planes` oben fuer das exakte Layout; masks
        406 B -> 51 B, planes 2.844 B -> 419 B = 347 gepackte + 72 rohe
        Bytes). `__getitem__` liefert dann die
        GEPACKTEN Bytes (kuerzere letzte Dimension) statt der entpackten
        Werte -- das Entpacken passiert bewusst NICHT hier pro Sample,
        sondern EINMAL pro Batch in train.py (`unpack_masks_batch`/
        `unpack_planes_batch`, Benchmark-Begruendung dort), NOCH VOR dem
        Device-Move. `self.bitpacked` (bool, nach dem Laden/Bauen gesetzt)
        zeigt Aufrufern, ob dieser Schritt noetig ist. Escape-Hatch
        `MOSAIC_CACHE_NOPACK=1` erzwingt das alte unkomprimierte Format
        (eigener Cache-Key-Suffix, siehe dort) -- dann liefert `__getitem__`
        weiterhin die vollen [406]/[79,6,6]-Werte wie vor v21 und
        `self.bitpacked` ist False."""
        import time
        import h5py

        if encoder not in ("flat", "2d"):
            raise ValueError(f"Unbekannter encoder={encoder!r} -- erlaubt: 'flat', '2d'")
        self.encoder = encoder
        # K7 (PREREG_entity_search_generations.md par.6, 2026-11-30): der
        # Ownership-Kopf samt Konjunktions-Erweiterung ist entfernt, also auch
        # sein Ziel. `conjunction_head` bleibt als Parameter nur, weil er im
        # Material des Fenster-Schluessels steht (unveraendert, siehe
        # `window_cache_key`); einschalten laesst er sich nicht mehr.
        if conjunction_head:
            raise ValueError("conjunction_head=True: der Konjunktions-/Ownership-Kopf ist seit "
                             "K7 (2026-11-30) entfernt, sein Ziel wird nicht mehr gebaut.")
        self.conjunction_head = False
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
        self._planes_h5_path = None
        self._planes_h5_file = None
        self._planes_eager_tensor = None
        self._planes_dataset_name = None  # 'planes' oder 'planes_packed' (RAM-Optimierung v21)
        self.bitpacked = False  # True, sobald masks/planes gepackt geladen/gebaut werden (unten)
        # E2-Arm (`file_cache_key._final_margin_key`): rohe Endmarge je Zustand,
        # NaN = unbekannt. None = Feld nicht aktiv; dann bleibt die Tupel-FORM
        # von `__getitem__`/`get_batch` exakt die bisherige.
        self.final_margin = None
        from file_cache_key import _final_margin_key
        _final_margin_active = _final_margin_key()
        # Ast M (`file_cache_key._margin_dist_key`): effektive Endmargin M* und
        # verbuchte Margin m_now je Zustand. None = nicht aktiv; Tupel-Form dann
        # unveraendert (Muster `final_margin`).
        self.margin_eff_final = None
        self.margin_now = None
        # g3 Faktor C (`file_cache_key._root_margin_moments_key`): Momente der Margin-Verteilung
        # der Suche an der Wurzel je Zustand [N] float64, NaN = Record ohne Feld. None = nicht
        # aktiv. Gehen NICHT ins Batch-Tupel (Tupel-Form unveraendert); train.py liest sie ueber
        # `search_margin_form.attach_search_form`.
        self.root_margin_mean = None
        self.root_margin_sq_mean = None
        # M1b (PREREG_entity_value_target.md par.4j): (lambda, p_root) je Zeile [N, 2],
        # gesetzt NUR durch `prepare_margin_side_mix`; None = Tupel-Form unveraendert.
        self.margin_side_mix = None
        # M1c (PREREG_entity_value_target.md par.4j): rekonstruierter Partieindex und die
        # 0/1-Maske des Margin-Wertverlusts der laufenden Epoche [N]; gesetzt NUR durch
        # `set_value_subsample_epoch`; None = Tupel-Form unveraendert.
        self.game_index = None
        self.value_subsample_w = None
        # g2-b49 (PREREG_entity_shared_base_towers.md par.5d): Verweis je Zeile [N, 3] int64 =
        # (Zeile der Lehrer-Tabelle oder -1, Verschiebung in ganzen Bereichen, Vorzeichen +-1 fuer
        # den Spielerwechsel am Folgezustand), gesetzt NUR durch
        # `margin_form_teacher.attach_teacher_form` (train.py --margin-form-teacher); None =
        # Tupel-Form unveraendert.
        self.margin_form_teacher_ref = None
        from file_cache_key import _margin_dist_key
        _margin_dist_active = _margin_dist_key()
        from file_cache_key import _root_margin_moments_key
        _root_margin_active = _root_margin_moments_key()
        # Klasse S/W: Policy-Masken der asymmetrischen Records, EINMAL je Bau
        # gelesen (dieselbe Quelle wie die beiden Cache-Schluessel).
        from file_cache_key import _aggr_own_q_eps_key, _mask_dice_trigger_key
        _aggr_eps_raw = _aggr_own_q_eps_key()
        _aggr_own_q_eps = None if _aggr_eps_raw is None else float(_aggr_eps_raw)
        _mask_dice_trigger = _mask_dice_trigger_key()
        # S1 des Netz-Tilings (par.4i-b): Zell-Ziel auf S0-Platzierungsschritten, EINMAL
        # je Bau gelesen (dieselbe Quelle wie die beiden Cache-Schluessel).
        from file_cache_key import _tiling_cell_policy_key
        _tiling_cell_policy = _tiling_cell_policy_key()
        # par.5d: Wertmaske der Wuerfelphase. None = Feld nicht aktiv; dann
        # bleiben Tupel-Form und Block-Inhalt exakt die bisherigen (Muster
        # `final_margin`).
        self.value_weights = None
        # par.12a: Zaehlung der Bootstrap-Quellen je Runde ({runde: [spaeterer
        # Record, Ausgang, ohne bootstrap_value]}); nur gesetzt, wenn dieser
        # Aufruf mit MOSAIC_BOOTSTRAP_SOURCE=trajectory tatsaechlich BAUT.
        self.trajectory_bootstrap_counts = None
        from file_cache_key import _mask_dice_phase_value_key
        _value_weights_active = _mask_dice_phase_value_key()

        if value_target_variant not in VALUE_TARGET_VARIANTS:
            raise ValueError(
                f"Unbekannte value_target_variant={value_target_variant!r} -- "
                f"erlaubt: {VALUE_TARGET_VARIANTS}"
            )

        # Fenster-Cache-Schluessel: Dateiliste, Traeger-Manifest, Schema,
        # Encoder, Zielvarianten, Packmodus. Der Rumpf ist am 2026-08-28 nach
        # `window_cache_key` (oben) ausgezogen worden, WEIL er ohne
        # Korpus-Ladung berechenbar sein muss -- `--cache-file` prueft damit
        # eine vorgelegte Cache-Datei, und `build_cache_parallel.py` praegt
        # denselben Schluessel dem zusammengefuegten Cache auf. Verhalten
        # unveraendert: dieselbe Verkettung, dieselbe Reihenfolge, derselbe
        # md5-Anschnitt.
        # Default aus der Umgebung: der BLOCK-Bau (build_cache_incremental) ruft
        # MosaicDataset ohne dieses Argument, sieht den Schalter also nur so.
        if moon_target_source is None:
            from file_cache_key import _moon_target_source_key
            moon_target_source = _moon_target_source_key()
        _wk = window_cache_key(data_dir, files, value_target_variant=value_target_variant,
                               encoder=encoder, conjunction_head=conjunction_head,
                               moon_target_source=moon_target_source)
        files = _wk.files
        policy_carrier_set = _wk.policy_carrier_set
        carrier_prefixes = _wk.carrier_prefixes
        cache_nopack = _wk.cache_nopack
        cache_key = _wk.key
        # g2-b49/g2-b62: voller Fenster-Schluessel nach aussen sichtbar, fuer die gespeicherte
        # Lehrer-Tabelle (margin_form_teacher.attach_teacher_form). Reine Zuweisung; der
        # Schluessel selbst und alle Pfade bleiben unveraendert.
        self.window_cache_key_full = _wk.key_full
        cache_path_h5 = os.path.join(data_dir, f".cache_{cache_key}.h5")
        cache_path_pt = os.path.join(data_dir, f".cache_{cache_key}.pt")
        # `cache_path_override` (Hebel 4, PREREG_cache_build_time.md par.6):
        # der Datei-Cache braucht einen EIGENEN Schluessel-Namensraum
        # (`per_file_cache_key`), nicht den Fenster-Schluessel oben. Statt die
        # Schluesselbildung hier zu verzweigen -- was den Fenster-Schluessel
        # anfassbar machen wuerde und damit jeden Bestands-Cache gefaehrdet --
        # nimmt der Aufrufer den fertigen Pfad mit. Default None = die Zeilen
        # darueber gelten unveraendert, Bestandsverhalten bit-identisch.
        #
        # Der `.pt`-Zweig bleibt bewusst am Fenster-Schluessel: er ist der
        # Altformat-Lesepfad, und ein Datei-Cache wird nie als .pt geschrieben.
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
        self.cache_file_info = None
        if cache_file is not None:
            if cache_path_override is not None:
                raise ValueError(
                    "cache_file und cache_path_override schliessen sich aus: der eine "
                    "prueft den Fenster-Schluessel, der andere umgeht ihn bewusst.")
            self.cache_file_info = verify_cache_file(cache_file, _wk)
            cache_path_h5 = cache_file
            print(f"📦 --cache-file: '{cache_file}' -- Schluessel {_wk.key} bestaetigt "
                  f"({len(files)} Dateien, {self.cache_file_info['rows']} Zustaende). "
                  f"Kein Cache-Bau.", flush=True)
        # Nach aussen sichtbar fuer den parallelen Bau
        # (PREREG_cache_build_time.md Hebel 1): die Worker bauen je eine
        # Datei-Teilmenge und geben nur DIESEN Pfad zurueck, statt die
        # Arrays durch die Prozess-Pipe zu schicken -- beim vollen Korpus
        # waeren das ueber 11 GB. Reine Zuweisung, kein Kontrollfluss.
        self.cache_path_h5 = cache_path_h5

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
        # `self.cache_file_info` bleibt hier absichtlich None -- es ist die
        # Selbstauskunft der OPTION `--cache-file` fuer das Trainings-Manifest
        # (train.py:1483 traegt es nur unter dieser Option nach).
        if cache_file is None and cache_path_override is None and os.path.exists(cache_path_h5):
            verify_cache_file(cache_path_h5, _wk, label="Cache-Fund ueber den Namen")
            print(f"📦 Namenspfad: '{os.path.basename(cache_path_h5)}' -- Schluessel "
                  f"{_wk.key} bestaetigt.", flush=True)

        if os.path.exists(cache_path_h5):
            # HDF5 Cache laden — deutlich schneller als .pt
            print(f"📦 Lade HDF5-Cache ({len(files)} Dateien)...")
            t0 = time.time()
            with h5py.File(cache_path_h5, 'r') as hf:
                self.states             = torch.from_numpy(hf['states'][:])
                # Duenne Policy-Ziele im RAM (sparse_policies.py; Fahrplan Stammdatei par.6c), Datei
                # unveraendert dicht; MOSAIC_POLICIES_DENSE=1 = Bestand.
                self.policies           = compact_policies(hf['policies'])
                self.values             = torch.from_numpy(hf['values'][:])
                # Bitpacking (RAM-Optimierung v21): selbstbeschreibend ueber
                # den Dataset-Namen (nicht ueber den aktuellen Env-Var-Stand)
                # -- `self.bitpacked` steuert unten in `__getitem__`/train.py,
                # ob masks/planes noch gepackt sind (Entpacken passiert dann
                # EINMAL pro Batch, siehe `unpack_masks_batch`/
                # `unpack_planes_batch`). 'masks_packed' vorhanden <=> Cache
                # wurde OHNE MOSAIC_CACHE_NOPACK=1 gebaut.
                self.bitpacked = 'masks_packed' in hf
                if self.bitpacked:
                    self.masks = torch.from_numpy(hf['masks_packed'][:])  # [N,51] uint8, gepackt
                else:
                    self.masks = torch.from_numpy(hf['masks'][:])         # [N,406] uint8, Bestandsformat
                self.moon_order_targets = torch.from_numpy(hf['moon_order_targets'][:])
                if 'policy_weights' in hf:
                    self.policy_weights = torch.from_numpy(hf['policy_weights'][:])
                else:  # alter Cache ohne Gewicht → alle 1.0
                    self.policy_weights = torch.ones(len(self.states), dtype=torch.float32)
                if 'points_forecast' in hf:
                    self.points_forecast = torch.from_numpy(hf['points_forecast'][:])
                else:  # alter Cache ohne Aux-Ziel → 0.0 (wird durch VALUE_SCHEMA_VERSION eh selten erreicht)
                    self.points_forecast = torch.zeros_like(self.values)
                if 'rounds' in hf:
                    self.rounds = torch.from_numpy(hf['rounds'][:])
                else:  # kann durch den Schema-Marker im Cache-Key eigentlich nicht auftreten
                    self.rounds = torch.zeros(len(self.states), dtype=torch.int8)
                if 'root_q' in hf:
                    self.root_q = torch.from_numpy(hf['root_q'][:])
                    self.root_q_mask = torch.from_numpy(hf['root_q_mask'][:])
                else:
                    # Alt-Cache ohne root_q (siehe ROOT_Q_CACHE_FIELDS-Kommentar
                    # oben) -- Maske komplett 0, identisch zu
                    # value_target_lambda=1.0 (Bestandsverhalten).
                    self.root_q = torch.zeros(len(self.states), dtype=torch.float32)
                    self.root_q_mask = torch.zeros(len(self.states), dtype=torch.float32)
                if 'opp_points_forecast' in hf:
                    self.opp_points_forecast = torch.from_numpy(hf['opp_points_forecast'][:])
                    self.opp_points_mask = torch.from_numpy(hf['opp_points_mask'][:])
                else:
                    # Alt-Cache ohne den Task-#28-Kopf (siehe
                    # OPP_POINTS_CACHE_FIELDS-Kommentar oben) -- Maske
                    # komplett 0, `values`/`points_forecast` bleiben unberuehrt.
                    self.opp_points_forecast = torch.zeros_like(self.values)
                    self.opp_points_mask = torch.zeros(len(self.states), dtype=torch.float32)
                if 'values_wdl' in hf:
                    self.values_wdl = torch.from_numpy(hf['values_wdl'][:])
                    self.wdl_outcome = torch.from_numpy(hf['wdl_outcome'][:])
                else:
                    # Task #34 (WDL_CACHE_FIELDS-Kommentar oben): kann durch
                    # den VALUE_SCHEMA_VERSION=16-Marker im Cache-Key
                    # eigentlich nicht auftreten (jeder Cache mit passendem
                    # Key wurde vom neuen Baucode geschrieben) -- defensiver
                    # Fallback trotzdem, gleiches Muster wie bei `rounds`.
                    # 0.5 = neutral/uninformativ (kein Ziel bekannt),
                    # -1.0 = "Ausgang unbekannt" (identisch zur Ownership-
                    # Konvention), NICHT 0.0 (das waere ein erfundenes
                    # "Niederlage"-Label).
                    self.values_wdl = torch.full_like(self.values, 0.5)
                    self.wdl_outcome = torch.full_like(self.values, -1.0)
                # K7: `ownership`, `endgame_margin`, `endgame_mask` werden nicht
                # mehr gelesen (Koepfe entfernt). Alt-Caches tragen sie noch,
                # neue nicht; Schluessel unveraendert (`RETIRED_CACHE_FIELDS`).
                if 'ranking_action_ids' in hf:
                    self.ranking_action_ids = torch.from_numpy(hf['ranking_action_ids'][:])
                    self.ranking_child_q    = torch.from_numpy(hf['ranking_child_q'][:])
                    self.ranking_mask       = torch.from_numpy(hf['ranking_mask'][:])
                else:
                    # Schema 19 (RANKING_CACHE_FIELDS): defensiver Fallback,
                    # kann durch den VALUE_SCHEMA_VERSION=19-Marker im
                    # Cache-Key eigentlich nicht auftreten (gleiches Muster
                    # wie bei endgame_margin/values_wdl) -- Maske komplett 0,
                    # IDs -1 (kein belegter Slot), Q 0.0.
                    self.ranking_action_ids = torch.full((len(self.states), RANKING_TOPK), -1, dtype=torch.int16)
                    self.ranking_child_q    = torch.zeros((len(self.states), RANKING_TOPK), dtype=torch.float16)
                    self.ranking_mask       = torch.zeros(len(self.states), dtype=torch.float32)
                # E2-Arm: nur bei gesetztem Knopf gelesen. Fehlt das Feld trotz
                # Knopf, ist der Schluessel falsch gebildet worden -- harter
                # Abbruch statt eines stillen E2-Laufs ohne Marge.
                if _final_margin_active:
                    if 'final_margin' not in hf:
                        raise RuntimeError(
                            f"HDF5-Cache {cache_path_h5}: MOSAIC_CACHE_FINAL_MARGIN=1, aber kein "
                            f"Feld 'final_margin' -- der Cache wurde ohne den Knopf gebaut. "
                            f"Bloecke und Monolith mit gesetztem Knopf neu bauen.")
                    self.final_margin = torch.from_numpy(hf['final_margin'][:])
                # Ast M: gleiche Regel wie E2 darueber.
                if _margin_dist_active:
                    if 'margin_eff_final' not in hf or 'margin_now' not in hf:
                        raise RuntimeError(
                            f"HDF5-Cache {cache_path_h5}: MOSAIC_CACHE_MARGIN_DIST=1, aber keine "
                            f"Felder 'margin_eff_final'/'margin_now' -- der Cache wurde ohne den "
                            f"Knopf gebaut. Bloecke und Monolith mit gesetztem Knopf neu bauen.")
                    self.margin_eff_final = torch.from_numpy(hf['margin_eff_final'][:])
                    self.margin_now = torch.from_numpy(hf['margin_now'][:])
                # g3 Faktor C: gleiche Regel wie oben.
                if _root_margin_active:
                    if 'root_margin_mean' not in hf or 'root_margin_sq_mean' not in hf:
                        raise RuntimeError(
                            f"HDF5-Cache {cache_path_h5}: MOSAIC_CACHE_ROOT_MARGIN_MOMENTS=1, aber "
                            f"keine Felder 'root_margin_mean'/'root_margin_sq_mean' -- der Cache "
                            f"wurde ohne den Knopf gebaut. Bloecke und Monolith mit gesetztem "
                            f"Knopf neu bauen.")
                    self.root_margin_mean = torch.from_numpy(hf['root_margin_mean'][:])
                    self.root_margin_sq_mean = torch.from_numpy(hf['root_margin_sq_mean'][:])
                # par.5d: Wertmaske der Wuerfelphase, gleiche Regel wie oben.
                if _value_weights_active:
                    if 'value_weights' not in hf:
                        raise RuntimeError(
                            f"HDF5-Cache {cache_path_h5}: MOSAIC_MASK_DICE_PHASE_VALUE=1, aber kein "
                            f"Feld 'value_weights' -- der Cache wurde ohne den Knopf gebaut. "
                            f"Bloecke und Monolith mit gesetztem Knopf neu bauen.")
                    self.value_weights = torch.from_numpy(hf['value_weights'][:])
                if self.encoder == "2d":
                    # Bitpacking (RAM-Optimierung v21): Dataset-Name
                    # selbstbeschreibend, unabhaengig vom `self.bitpacked`-
                    # Wert oben (der ueber `masks_packed` bestimmt wird) --
                    # beide werden zwar immer gemeinsam im selben Bauschritt
                    # geschrieben, die getrennte Pruefung ist defensiv gegen
                    # Cache-Korruption (klarer Fehler statt stillem Fallback).
                    if 'planes_packed' in hf:
                        self._planes_dataset_name = 'planes_packed'
                    elif 'planes' in hf:
                        self._planes_dataset_name = 'planes'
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
                    self._planes_h5_path = _resolve_planes_h5_path(cache_path_h5)
                else:
                    self._planes_h5_path = None
                    self._planes_dataset_name = None
            print(f"Datensatz geladen: {len(self.states)} Züge. "
                  f"(Features pro Zug: {self.states.shape[1]}) — {time.time()-t0:.1f}s")

        elif os.path.exists(cache_path_pt):
            # Alten .pt Cache laden und nach HDF5 migrieren -- kann fuer
            # encoder="2d" praktisch nie greifen (der "+enc2d_v2"-Key-Suffix
            # existiert erst seit Task #11 Phase 2, ein .pt-Cache mit diesem
            # Key kann also nicht vorliegen), aber defensiv statt eines
            # stillen `planes=None` trotzdem hart pruefen.
            if self.encoder == "2d":
                raise RuntimeError(
                    f"Alter .pt-Cache {cache_path_pt} passt zum '+enc2d_v2'-Key -- das kann "
                    f"eigentlich nicht vorkommen (der Suffix ist neuer als jeder .pt-Cache). "
                    f"Cache-Datei loeschen und neu bauen lassen."
                )
            if _final_margin_active:
                # Kann praktisch nicht greifen ("+finalmargin_v1" ist juenger als
                # jeder .pt-Cache); defensiv wie der 2d-Guard darueber.
                raise RuntimeError(
                    f"Alter .pt-Cache {cache_path_pt} passt zum '+finalmargin_v1'-Key -- das kann "
                    f"eigentlich nicht vorkommen. Cache-Datei loeschen und neu bauen lassen.")
            if _root_margin_active:
                # g3 Faktor C: wie der Guard darueber ("+rootmarginmoments_v1" ist juenger als
                # jeder .pt-Cache).
                raise RuntimeError(
                    f"Alter .pt-Cache {cache_path_pt} passt zum '+rootmarginmoments_v1'-Key -- das "
                    f"kann eigentlich nicht vorkommen. Cache-Datei loeschen und neu bauen lassen.")
            if _margin_dist_active:
                # Ast M: wie der Guard darueber ("+margindist_v1" ist juenger als
                # jeder .pt-Cache).
                raise RuntimeError(
                    f"Alter .pt-Cache {cache_path_pt} passt zum '+margindist_v1'-Key -- das kann "
                    f"eigentlich nicht vorkommen. Cache-Datei loeschen und neu bauen lassen.")
            if _value_weights_active:
                # par.5d: wie der Guard darueber ("+maskdicephasevalue_v1" ist
                # juenger als jeder .pt-Cache).
                raise RuntimeError(
                    f"Alter .pt-Cache {cache_path_pt} passt zum '+maskdicephasevalue_v1'-Key -- das "
                    f"kann eigentlich nicht vorkommen. Cache-Datei loeschen und neu bauen lassen.")
            print(f"📦 Migriere .pt → HDF5 Cache...")
            t0 = time.time()
            bundle = torch.load(cache_path_pt, weights_only=False)
            self.states             = bundle["states"] if isinstance(bundle["states"], torch.Tensor) else torch.stack(bundle["states"])
            self.policies           = bundle["policies"] if isinstance(bundle["policies"], torch.Tensor) else torch.stack(bundle["policies"])
            self.values             = bundle["values"] if isinstance(bundle["values"], torch.Tensor) else torch.stack(bundle["values"])
            self.masks              = bundle["masks"] if isinstance(bundle["masks"], torch.Tensor) else torch.stack(bundle["masks"])
            mot = bundle.get("moon_order_targets")
            if mot is None:
                mot = [torch.full((5,), -1.0) for _ in self.states]
            self.moon_order_targets = mot if isinstance(mot, torch.Tensor) else torch.stack(mot)
            self.policy_weights = torch.ones(len(self.states), dtype=torch.float32)  # Legacy → 1.0
            self.points_forecast = torch.zeros_like(self.values)  # Legacy .pt kennt kein Aux-Ziel
            self.rounds = torch.zeros(len(self.states), dtype=torch.int8)  # Legacy .pt kennt keine Runden
            # Legacy .pt stammt aus einer Aera lange vor root_q (Commit
            # 2718b9a) -- Maske komplett 0, siehe ROOT_Q_CACHE_FIELDS-Kommentar.
            self.root_q = torch.zeros(len(self.states), dtype=torch.float32)
            self.root_q_mask = torch.zeros(len(self.states), dtype=torch.float32)
            # Legacy .pt kennt auch keinen Task-#28-Kopf -- gleiches
            # Fallback-Muster wie root_q oben.
            self.opp_points_forecast = torch.zeros_like(self.values)
            self.opp_points_mask = torch.zeros(len(self.states), dtype=torch.float32)
            # Legacy .pt stammt lange vor Task #34 -- gleiches Fallback-Muster
            # wie root_q/opp_points oben (siehe WDL_CACHE_FIELDS-Kommentar).
            self.values_wdl = torch.full_like(self.values, 0.5)
            self.wdl_outcome = torch.full_like(self.values, -1.0)
            # Legacy .pt stammt lange vor Schema 19 -- gleiches Fallback-
            # Muster wie endgame_margin oben (siehe RANKING_CACHE_FIELDS-
            # Kommentar): Maske komplett 0, IDs -1, Q 0.0.
            self.ranking_action_ids = torch.full((len(self.states), RANKING_TOPK), -1, dtype=torch.int16)
            self.ranking_child_q    = torch.zeros((len(self.states), RANKING_TOPK), dtype=torch.float16)
            self.ranking_mask       = torch.zeros(len(self.states), dtype=torch.float32)
            # Als HDF5 speichern
            with h5py.File(cache_path_h5, 'w') as hf:
                hf.create_dataset('states',              data=self.states.numpy(),              **CACHE_COMPRESSION)
                hf.create_dataset('policies',            data=self.policies.numpy(),            **CACHE_COMPRESSION)
                hf.create_dataset('values',               data=self.values.numpy(),              **CACHE_COMPRESSION)
                hf.create_dataset('masks',               data=self.masks.numpy(),               **CACHE_COMPRESSION)
                hf.create_dataset('moon_order_targets',  data=self.moon_order_targets.numpy(),  **CACHE_COMPRESSION)
                hf.create_dataset('policy_weights',      data=self.policy_weights.numpy(),      **CACHE_COMPRESSION)
                hf.create_dataset('points_forecast',     data=self.points_forecast.numpy(),     **CACHE_COMPRESSION)
                hf.create_dataset('rounds',              data=self.rounds.numpy(),              **CACHE_COMPRESSION)
                hf.create_dataset('root_q',              data=self.root_q.numpy(),              **CACHE_COMPRESSION)
                hf.create_dataset('root_q_mask',         data=self.root_q_mask.numpy(),         **CACHE_COMPRESSION)
                hf.create_dataset('opp_points_forecast', data=self.opp_points_forecast.numpy(), **CACHE_COMPRESSION)
                hf.create_dataset('opp_points_mask',     data=self.opp_points_mask.numpy(),     **CACHE_COMPRESSION)
                hf.create_dataset('values_wdl',          data=self.values_wdl.numpy(),          **CACHE_COMPRESSION)
                hf.create_dataset('wdl_outcome',         data=self.wdl_outcome.numpy(),         **CACHE_COMPRESSION)
                hf.create_dataset('ranking_action_ids',  data=self.ranking_action_ids.numpy(),  **CACHE_COMPRESSION)
                hf.create_dataset('ranking_child_q',     data=self.ranking_child_q.numpy(),     **CACHE_COMPRESSION)
                hf.create_dataset('ranking_mask',        data=self.ranking_mask.numpy(),        **CACHE_COMPRESSION)
                # Gleiche Selbstauskunft wie im regulaeren Schreibweg unten:
                # die migrierte Datei liegt ohnehin unter `.cache_<key>.h5`,
                # das Attribut sagt denselben Schluessel nur pruefbar.
                stamp_cache_key_attrs(hf, _wk)
            os.remove(cache_path_pt)
            self._planes_h5_path = None  # kann hier nur "flat" sein, s.o. Guard
            print(f"Datensatz geladen + migriert: {len(self.states)} Züge. "
                  f"(Features pro Zug: {self.states.shape[1]}) — {time.time()-t0:.1f}s")

        else:
            print(f"Lade Daten aus {len(files)} Dateien...")
            t0 = time.time()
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
                      f"({_bv_knobs}), TD_LAMBDA={TD_LAMBDA} -- WDL-Bootstrap aus dieser Quelle, "
                      f"ohne Stuetzstelle der Ausgang.", flush=True)
            elif TD_LAMBDA != TD_LAMBDA_DEFAULT:
                # par.19.4 (b14a) ohne Quellenwechsel waere zulaessig; die
                # Zeile macht den Knopf im Log sichtbar.
                print(f"🔧 TD_LAMBDA={TD_LAMBDA} (MOSAIC_TD_LAMBDA, Bestand 0.5).", flush=True)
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
            final_margin_l = [] if _final_margin_active else None
            # Ast M: M* (geklemmt, Gleichstand +-1, NaN = unbekannt) und m_now, nur mit Knopf.
            margin_eff_final_l = [] if _margin_dist_active else None
            margin_now_l = [] if _margin_dist_active else None
            # g3 Faktor C: Momente der Suche an der Wurzel, NaN = Feld fehlt im Record.
            root_margin_mean_l = [] if _root_margin_active else None
            root_margin_sq_mean_l = [] if _root_margin_active else None
            # par.5d: Wertgewicht je Record (0 = Wuerfelphase), nur mit Knopf.
            value_weights_l = [] if _value_weights_active else None
            # Task #11 Phase 2: Planes-Puffer NUR im 2D-Modus gesammelt (leere
            # Liste bei encoder="flat" -> keine zusaetzliche Rechenzeit/Speicher
            # im Bestandsverhalten). uint8 (0/1) statt float32, siehe
            # `encoder`-Doku oben -- binaere Kanaele plus die zwei
            # wertetragenden Spezialfeld-Kanaele am Ende.
            planes_l = [] if self.encoder == "2d" else None

            # TRAEGERAGNOSTISCHER BLOCK (2026-08-31, Nutzer-Auftrag): baut diese
            # Instanz EINEN Datei-Block (`cache_path_override`), dann traegt der
            # Block `pol_w` ohne Traeger-Maske. Die Maske gehoert zum FENSTER und
            # wird beim Zusammenfuegen angewandt -- sonst entwertet jeder
            # Manifest-Wechsel den ganzen Blockbestand, obwohl sich an den Daten
            # nichts aendert. Im Fenster-Modus (kein Override) gilt die Maske
            # unveraendert hier.
            _block_mode = cache_path_override is not None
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
                file_policy_carrier = True if _block_mode else _is_policy_carrier(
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
                                val = TD_LAMBDA * own_bootstrap + (1.0 - TD_LAMBDA) * val
                                points_val = TD_LAMBDA * points_bootstrap + (1.0 - TD_LAMBDA) * points_val
                                # Task #28: identischer TD-Blend, opp-Seite
                                # (gleiches TD_LAMBDA, gleiche Blend-Formel).
                                opp_points_val = (TD_LAMBDA * opp_bootstrap
                                                  + (1.0 - TD_LAMBDA) * opp_points_val)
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
                                    value_wdl = TD_LAMBDA * bvp + (1.0 - TD_LAMBDA) * wdl_outcome_val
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
                                    value_wdl = TD_LAMBDA * bvp + (1.0 - TD_LAMBDA) * wdl_outcome_val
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
                                    value_wdl = TD_LAMBDA * bvp + (1.0 - TD_LAMBDA) * wdl_outcome_val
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
                                    value_wdl = TD_LAMBDA * bvp + (1.0 - TD_LAMBDA) * wdl_outcome_val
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
                        # sind per Definition legal — immer in die Maske aufnehmen.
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
                        _cell_target = tiling_cell_policy_distribution(step) if _tiling_cell_policy else None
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
                        if _cell_target is not None:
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
                        # Klasse S/W (PREREG_asymmetric_selfplay.md par.3/par.3a):
                        # S-Maske nach `own_q_gap > eps` und optionale
                        # `dice_trigger`-Maske, beide hinter Knoepfen in BEIDEN
                        # Cache-Schluesseln. Ohne Knoepfe wirkungslos.
                        if asymmetric_policy_masked(step, _aggr_own_q_eps, _mask_dice_trigger):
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

            # par.12a: Zusammenfassung der Bootstrap-Quellen je Bauaufruf (ueber
            # alle Dateien dieses Baus). Im Block-Modus (eine Datei je Bau)
            # bleibt es beim Attribut: `tools/build_cache_incremental.py`
            # summiert die Bloecke und druckt EINE Zusammenfassung je Lauf,
            # statt je Datei sechs Zeilen in den Fortschritt zu streuen.
            self.trajectory_bootstrap_counts = traj_counts
            if traj_counts is not None and not _block_mode:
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

            # Bitpacking (RAM-Optimierung v21, PREREG_v21_window.md "RAM-
            # Voraussetzung"): `masks` ist striktes 0/1 (`_pack_bits`),
            # `planes` nur in seinem binaeren Vorderteil (`_pack_planes`) --
            # verlustfrei in beiden Faellen (masks 406->51 B,
            # planes 2844->419 B je Sample, exaktes Layout siehe
            # `_pack_bits`-Kopf-Kommentar oben). `cache_nopack` (bereits Teil
            # des Cache-Keys, s.o.) erzwingt als Notausstieg das alte
            # unkomprimierte Format 1:1. `masks_np`/`planes_np` werden ab hier
            # durch die (ggf. gepackte) Speicherform ERSETZT -- alles danach
            # (HDF5-Schreiben, `self.masks`) bleibt dadurch unabhaengig vom
            # Packmodus unveraendert einfach.
            self.bitpacked = not cache_nopack
            planes_orig_shape = (NUM_PLANES_CHANNELS, 6, 6)
            if self.bitpacked:
                masks_np = _pack_bits(masks_np)  # [N,406] -> [N,51]
                if planes_np is not None:
                    # `_pack_planes`, NICHT `_pack_bits`: der Block ist seit den
                    # zwei Spezialfeld-Kanaelen nicht mehr durchweg binaer.
                    planes_np = _pack_planes(planes_np)  # [N,79,6,6] -> [N,419]

            print(f"Datensatz geladen: {len(states_np)} Züge. "
                  f"(Features pro Zug: {states_np.shape[1]}) — {time.time()-t0:.1f}s")
            print(f"💾 Speichere HDF5-Cache...")
            _masks_key = 'masks_packed' if self.bitpacked else 'masks'
            _planes_key = 'planes_packed' if self.bitpacked else 'planes'
            with h5py.File(cache_path_h5, 'w') as hf:
                hf.create_dataset('states',               data=states_np,    **CACHE_COMPRESSION)
                hf.create_dataset('policies',             data=policies_np,  **CACHE_COMPRESSION)
                hf.create_dataset('values',               data=values_np,    **CACHE_COMPRESSION)
                hf.create_dataset(_masks_key,             data=masks_np,     **CACHE_COMPRESSION)
                if self.bitpacked:
                    hf[_masks_key].attrs['orig_count'] = NUM_ACTIONS
                hf.create_dataset('moon_order_targets',   data=moon_np,      **CACHE_COMPRESSION)
                hf.create_dataset('policy_weights',       data=polw_np,      **CACHE_COMPRESSION)
                hf.create_dataset('points_forecast',      data=points_np,    **CACHE_COMPRESSION)
                hf.create_dataset('rounds',               data=rounds_np,    **CACHE_COMPRESSION)
                hf.create_dataset('root_q',               data=root_q_np,      **CACHE_COMPRESSION)
                hf.create_dataset('root_q_mask',          data=root_q_mask_np, **CACHE_COMPRESSION)
                hf.create_dataset('opp_points_forecast',  data=opp_points_np,      **CACHE_COMPRESSION)
                hf.create_dataset('opp_points_mask',      data=opp_points_mask_np, **CACHE_COMPRESSION)
                hf.create_dataset('values_wdl',           data=value_wdl_np,     **CACHE_COMPRESSION)
                hf.create_dataset('wdl_outcome',          data=wdl_outcome_np,   **CACHE_COMPRESSION)
                hf.create_dataset('ranking_action_ids',   data=ranking_ids_np,   **CACHE_COMPRESSION)
                hf.create_dataset('ranking_child_q',      data=ranking_q_np,     **CACHE_COMPRESSION)
                hf.create_dataset('ranking_mask',         data=ranking_mask_np,  **CACHE_COMPRESSION)
                if final_margin_np is not None:
                    hf.create_dataset('final_margin',     data=final_margin_np,  **CACHE_COMPRESSION)
                if margin_eff_final_np is not None:
                    hf.create_dataset('margin_eff_final', data=margin_eff_final_np, **CACHE_COMPRESSION)
                    hf.create_dataset('margin_now',       data=margin_now_np,       **CACHE_COMPRESSION)
                if root_margin_mean_np is not None:
                    hf.create_dataset('root_margin_mean',    data=root_margin_mean_np,    **CACHE_COMPRESSION)
                    hf.create_dataset('root_margin_sq_mean', data=root_margin_sq_mean_np, **CACHE_COMPRESSION)
                if value_weights_np is not None:
                    hf.create_dataset('value_weights',    data=value_weights_np, **CACHE_COMPRESSION)
                if planes_np is not None:
                    hf.create_dataset(_planes_key,        data=planes_np,    **CACHE_COMPRESSION)
                    if self.bitpacked:
                        hf[_planes_key].attrs['orig_shape'] = planes_orig_shape
                # Selbstauskunft der Datei (2026-08-28): fuer welches Fenster
                # ist dieser Cache gebaut? Ohne das Attribut kann `--cache-file`
                # eine vorgelegte Datei nicht pruefen -- und ein ungeprueft
                # benutzter Cache ist genau der stille Obermengen-Fehler
                # (Voll-Korpus-Cache gegen ein Val-Split-Fenster). Reines
                # Zusatz-Attribut: Datasets, dtypes und Werte sind unberuehrt,
                # jeder Lesepfad sieht dieselbe Datei wie vorher.
                stamp_cache_key_attrs(hf, _wk)
            print(f"✅ Cache gespeichert: {cache_path_h5} (Fenster-Schluessel {_wk.key})")
            # RAM-Fix: `planes_np` (die groesste Einzelstruktur, ~3,6 GB beim
            # vollen Korpus, dank Bitpacking jetzt ~450 MB) wird NACH dem
            # Schreiben verworfen statt als `self.planes` fuer die gesamte
            # Trainingsdauer im RAM zu bleiben -- `_open_planes_h5` liest ab
            # jetzt lazy aus der gerade geschriebenen Datei, identisch zum
            # Cache-Lade-Pfad oben.
            # Hinweis: `_resolve_planes_h5_path` liest hier NUR den Pfad um --
            # die Datei selbst wird weiterhin unter `cache_path_h5` (regulaerer
            # Ort) geschrieben; ein Override muesste die frisch geschriebene
            # Datei zusaetzlich manuell an den Override-Ort kopieren.
            self._planes_dataset_name = _planes_key if planes_np is not None else None
            self._planes_h5_path = _resolve_planes_h5_path(cache_path_h5) if planes_np is not None else None
            del planes_np

            self.states             = torch.from_numpy(states_np)
            self.policies           = compact_policies(policies_np)
            del policies_np
            self.values             = torch.from_numpy(values_np)
            self.masks              = torch.from_numpy(masks_np)
            self.moon_order_targets = torch.from_numpy(moon_np)
            self.policy_weights     = torch.from_numpy(polw_np)
            self.points_forecast    = torch.from_numpy(points_np)
            self.rounds             = torch.from_numpy(rounds_np)
            self.root_q             = torch.from_numpy(root_q_np)
            self.root_q_mask        = torch.from_numpy(root_q_mask_np)
            self.opp_points_forecast = torch.from_numpy(opp_points_np)
            self.opp_points_mask     = torch.from_numpy(opp_points_mask_np)
            self.values_wdl          = torch.from_numpy(value_wdl_np)
            self.wdl_outcome         = torch.from_numpy(wdl_outcome_np)
            self.ranking_action_ids  = torch.from_numpy(ranking_ids_np)
            self.ranking_child_q     = torch.from_numpy(ranking_q_np)
            self.ranking_mask        = torch.from_numpy(ranking_mask_np)
            if final_margin_np is not None:
                self.final_margin    = torch.from_numpy(final_margin_np)
            if margin_eff_final_np is not None:
                self.margin_eff_final = torch.from_numpy(margin_eff_final_np)
                self.margin_now       = torch.from_numpy(margin_now_np)
            if root_margin_mean_np is not None:
                self.root_margin_mean    = torch.from_numpy(root_margin_mean_np)
                self.root_margin_sq_mean = torch.from_numpy(root_margin_sq_mean_np)
            if value_weights_np is not None:
                self.value_weights   = torch.from_numpy(value_weights_np)
            # `self._planes_h5_path` wurde oben bereits gesetzt (RAM-Fix) --
            # kein `self.planes`-Tensor mehr hier.

        self.input_size = self.states.shape[1] if len(self.states) > 0 else 100
        self.value_target_variant = value_target_variant
        self._maybe_load_planes_eager()

    def _maybe_load_planes_eager(self):
        """Laedt den kompletten Planes-HDF5-Inhalt EINMALIG ins RAM
        (`self._planes_eager_tensor`) -- Task #11 Phase 2, seit 2026-07-31
        STANDARDVERHALTEN (vorher lazy als Standard, siehe Historie unten).

        GEMESSENER GRUND FUER DIE UMKEHR: `hf['planes'][idx]`-Einzelzugriffe
        auf den lzf-komprimierten Cache sind ~400.000x langsamer als ein
        In-RAM-Indexzugriff nach einmaligem Voll-Read (205 ms/Sample lazy vs.
        0,5 µs/Sample in-RAM, gemessen auf dem echten 1,3-Mio-Sample-2D-
        Trainingscache) -- bei Batch=256 macht das ~52 s/Batch allein fuer
        Planes-I/O, ein Epoche-1-Batch-100-Herzschlag waere erst nach ~87 min
        faellig gewesen. Die drei vermeintlichen "stillen Abstuerze" des
        lazy-Pfads (2026-07-31) waren mit hoher Wahrscheinlichkeit KEINE
        Abstuerze, sondern kriechend langsame, technisch weiterlaufende
        Prozesse, die beim Task-Management (Stop/Resume) beendet wurden --
        nicht ein Speicherproblem, das laut System-RAM-Log (34,3 GB, 3,6 GB
        Planes je Split) nie real existiert hat.

        `MOSAIC_PLANES_LAZY=1` schaltet auf den lazy Pro-Index-HDF5-Zugriff
        zurueck -- NUR fuer echt knappe RAM-Verhaeltnisse gedacht (Faktor
        ~400.000x langsamer nachweislich in Kauf zu nehmen, wenn 3,6 GB/Split
        nicht ins RAM passen). Kein Effekt bei encoder="flat" (kein
        `_planes_h5_path`)."""
        if self._planes_h5_path is None:
            return
        if os.environ.get("MOSAIC_PLANES_LAZY") == "1":
            print(f"ℹ️  MOSAIC_PLANES_LAZY=1: Planes bleiben lazy (h5py-Pro-Index-Zugriff) -- "
                  f"NUR fuer knappe RAM-Verhaeltnisse gedacht, ~400.000x langsamer als in-RAM "
                  f"(gemessen 2026-07-31, siehe Docstring).")
            return
        import h5py
        # `self._planes_dataset_name`: 'planes_packed' oder 'planes' (RAM-
        # Optimierung v21, Bitpacking) -- selbstbeschreibend am Cache
        # bestimmt, kein zusaetzlicher Zustand noetig.
        with h5py.File(self._planes_h5_path, "r") as hf:
            arr = hf[self._planes_dataset_name][:]
        self._planes_eager_tensor = torch.from_numpy(arr)
        gb = self._planes_eager_tensor.element_size() * self._planes_eager_tensor.nelement() / 1e9
        print(f"Planes komplett ins RAM geladen ({tuple(self._planes_eager_tensor.shape)}, {gb:.2f} GB"
              f"{', gepackt' if self.bitpacked else ''}).")

    def __len__(self): return len(self.states)

    def apply_value_target_lambda(self, lam: float, wdl: bool = False) -> float:
        """λ-Misch-Value-Target-Experiment (Willemsen et al. 2021, "soft-Z"):
        mischt ein Value-Target IN-PLACE mit dem rohen Root-Suchwert
        `self.root_q` ueberall dort, wo `self.root_q_mask` 1 ist --
        `target = lam*target + (1-lam)*root_q(-Skala je nach Zweig)`.
        Samples ohne root_q (Maske 0, z.B. Ein-Aktion-Zuege oder Dateien ohne
        das Feld) bleiben unveraendert (identisch zu lam=1.0), unabhaengig
        von `lam`.

        KORREKTHEITS-FIX (Koordinator-Befund 2026-08-08): frueher mischte
        diese Methode IMMER `self.values` (tanh-Ziel), auch wenn train.py
        mit `--value-head wdl` gegen `self.values_wdl` trainierte -- die
        Mischung lief damit fuer WDL-Laeufe komplett ins Leere (Metriken
        eines λ<1.0-Laufs waren bit-nah identisch zu λ=1.0). `wdl` waehlt
        jetzt explizit das tatsaechlich trainierte Zielfeld:

        - `wdl=False` (Default/Bestandsverhalten): mischt `self.values`
          (tanh-Ziel, Skala [-1,1]) -- fuer diesen Zweig ist nichts anders
          als vorher, `lam=1.0` laesst `self.values` weiterhin KOMPLETT
          UNVERAENDERT (frueher Return-Pfad, keine Tensor-Operation).
        - `wdl=True`: mischt stattdessen `self.values_wdl` (WDL-Ziel, Skala
          [0,1]). SKALEN-DETAIL: `self.root_q` liegt im Cache remapped auf
          [-1,1] (Cache-Bau: `root_q_l.append(float(rq) * 2.0 - 1.0)`),
          `values_wdl` dagegen auf [0,1] (Gewinnwahrscheinlichkeit). Vor der
          Mischung wird root_q daher zurueckgerechnet: `p_root = (root_q+1)/2`
          -- sonst liefe ein [-1,1]-Rohwert direkt in ein [0,1]-Ziel und das
          Ergebnis koennte aus [0,1] herauslaufen (z.B. root_q=-1 wuerde ohne
          Remap ein Ziel von -1 statt 0 mischen). `self.values` bleibt im
          `wdl=True`-Zweig unangetastet, `self.values_wdl` bleibt im
          `wdl=False`-Zweig unangetastet -- jeder Aufruf ruehrt GENAU eines
          der beiden Zielfelder an.

        λ wirkt hier bewusst VOR/unabhaengig von `--wdl-hard-only`
        (trainiert stattdessen auf dem rohen `wdl_outcome`, siehe train.py)
        und `_destretch_wdl_target` (entstaucht `targets_v_wdl` erst im
        Trainings-Loop) -- diese Methode mischt nur das Cache-Feld, das
        `--wdl-hard-only`/destretch als Eingabe sehen.

        Aufrufer (train.py) ruft dies EINMALIG je Dataset (Train- UND
        Val-Split) direkt NACH dem Laden auf, VOR dem `DataLoader`-Wrap --
        jeder Batch liest danach automatisch aus dem gemischten Zielfeld,
        keine Aenderung an `__getitem__`/der Tupel-Form noetig.

        Rueckgabe: Anteil der Samples mit `root_q_mask==1` (Praesenz-Anteil,
        NICHT abhaengig von `lam`/`wdl`) -- fuer das train.py-Logging (PREREG
        verlangt den Misch-Anteil dokumentiert, auch bei lam=1.0 informativ)."""
        if not (0.0 <= lam <= 1.0):
            raise ValueError(
                f"value_target_lambda={lam!r} ausserhalb [0,1] -- harter Abbruch "
                f"statt stillem Clamp (siehe train.py --load-Footgun-Historie)."
            )
        n = len(self.values)
        if n == 0:
            return 0.0
        frac = float(self.root_q_mask.mean().item())
        if lam < 1.0:
            mask_col = self.root_q_mask.unsqueeze(1).bool()  # [N] -> [N,1], matcht self.values/values_wdl
            root_q_col = self.root_q.unsqueeze(1)
            if wdl:
                # Skalen-Fix: root_q ([-1,1]) zurueck auf [0,1] wie values_wdl.
                p_root_col = (root_q_col + 1.0) / 2.0
                mixed = lam * self.values_wdl + (1.0 - lam) * p_root_col
                # Defensiv geclampt: lam in [0,1] und p_root_col in [0,1] (da
                # root_q in [-1,1]) garantieren eine Konvexkombination in
                # [0,1] nur MATHEMATISCH exakt -- Float-Rundung koennte
                # hauchduenn drueber/drunter landen; klare Grenze statt
                # stillem Downstream-Effekt auf die BCE-Loss (Log(0) o.ae.).
                mixed = mixed.clamp(0.0, 1.0)
                self.values_wdl = torch.where(mask_col, mixed, self.values_wdl)
            else:
                mixed = lam * self.values + (1.0 - lam) * root_q_col
                self.values = torch.where(mask_col, mixed, self.values)
        return frac

    def apply_value_target_lambda_by_round(self, lams, wdl: bool = False) -> float:
        """Wie `apply_value_target_lambda`, aber mit einem lambda JE RUNDE.

        `lams` = fuenf Werte fuer Runde 1..5 (Feld `self.rounds`, Runde des
        Zustands), je in [0,1]. Je Zeile gilt `lam = lams[round - 1]`; gemischt
        wird wie im skalaren Zweig nur, wo `root_q_mask` 1 ist
        (PREREG_entity_search_generations.md par.4e). Eine Runde ausserhalb
        1..5 ist ein harter Abbruch, kein stilles Weglassen.
        Rueckgabe: Praesenz-Anteil von root_q wie beim skalaren Zweig."""
        lams = [float(x) for x in lams]
        if len(lams) != 5:
            raise ValueError(f"value_target_lambda_by_round braucht 5 Werte (R1..R5), nicht {len(lams)}")
        for x in lams:
            if not (0.0 <= x <= 1.0):
                raise ValueError(f"value_target_lambda_by_round: {x!r} ausserhalb [0,1]")
        n = len(self.values)
        if n == 0:
            return 0.0
        rounds = self.rounds.view(-1).long()
        if bool(((rounds < 1) | (rounds > 5)).any()):
            bad = sorted(set(int(r) for r in rounds[(rounds < 1) | (rounds > 5)].unique()))
            raise ValueError(f"value_target_lambda_by_round: Runden ausserhalb 1..5 im Datensatz: {bad}")
        frac = float(self.root_q_mask.mean().item())
        lam_col = torch.tensor(lams, dtype=torch.float32)[rounds - 1].unsqueeze(1)
        mask_col = self.root_q_mask.unsqueeze(1).bool()
        root_q_col = self.root_q.unsqueeze(1)
        if wdl:
            lam_col = lam_col.to(self.values_wdl.dtype)
            p_root_col = (root_q_col + 1.0) / 2.0
            mixed = (lam_col * self.values_wdl + (1.0 - lam_col) * p_root_col).clamp(0.0, 1.0)
            self.values_wdl = torch.where(mask_col, mixed, self.values_wdl)
        else:
            lam_col = lam_col.to(self.values.dtype)
            mixed = lam_col * self.values + (1.0 - lam_col) * root_q_col
            self.values = torch.where(mask_col, mixed, self.values)
        return frac

    def prepare_margin_side_mix(self, lams) -> float:
        """M1b (PREREG_entity_value_target.md par.4j, "Suchwert-Beimischung"): legt
        `self.margin_side_mix` [N, 2] = (lambda, p_root) an, das `__getitem__`/`get_batch`
        hinter `margin_now` anhaengen und `margin_dist.margin_dist_loss(side_mix=...)` liest.

        lambda = `lams[round - 1]` (Gewicht des Ausgangs, par.4e), aber 1.0 wo
        `root_q_mask` 0 ist (Zeile ohne Suchwert). p_root = (root_q + 1) / 2, weil
        `self.root_q` im Cache auf [-1,1] liegt (siehe `apply_value_target_lambda`).
        Die Zielfelder `values`/`values_wdl` bleiben unberuehrt.
        Rueckgabe: Praesenz-Anteil von root_q wie `apply_value_target_lambda_by_round`."""
        lams = [float(x) for x in lams]
        if len(lams) != 5:
            raise ValueError(f"margin side mix braucht 5 Werte (R1..R5), nicht {len(lams)}")
        for x in lams:
            if not (0.0 <= x <= 1.0):
                raise ValueError(f"margin side mix: {x!r} ausserhalb [0,1]")
        if getattr(self, "margin_eff_final", None) is None:
            raise ValueError("margin side mix ohne Feld 'margin_eff_final' (MOSAIC_CACHE_MARGIN_DIST)")
        n = len(self.margin_eff_final)
        if n == 0:
            self.margin_side_mix = torch.zeros(0, 2, dtype=torch.float32)
            return 0.0
        rounds = self.rounds.view(-1).long()
        if bool(((rounds < 1) | (rounds > 5)).any()):
            bad = sorted(set(int(r) for r in rounds[(rounds < 1) | (rounds > 5)].unique()))
            raise ValueError(f"margin side mix: Runden ausserhalb 1..5 im Datensatz: {bad}")
        has_q = self.root_q_mask.view(-1) > 0.5
        lam = torch.tensor(lams, dtype=torch.float32)[rounds - 1]
        lam = torch.where(has_q, lam, torch.ones_like(lam))
        p_root = ((self.root_q.view(-1).float() + 1.0) / 2.0).clamp(0.0, 1.0)
        p_root = torch.where(has_q, p_root, torch.zeros_like(p_root))
        self.margin_side_mix = torch.stack([lam, p_root], dim=1).contiguous()
        return float(has_q.float().mean().item())

    def set_value_subsample_epoch_by_round(self, q_by_round, epoch: int, seed: int) -> float:
        """Wie `set_value_subsample_epoch`, aber mit einem q je Runde
        (`margin_dist.value_subsample_mask_by_round`, Gruppen (Partie, Runde))."""
        from margin_dist import reconstruct_game_index, value_subsample_mask_by_round
        if getattr(self, "margin_eff_final", None) is None:
            raise ValueError("value subsample ohne Feld 'margin_eff_final' (MOSAIC_CACHE_MARGIN_DIST)")
        if self.game_index is None:
            self.game_index = reconstruct_game_index(self.rounds, self.margin_eff_final)
        self.value_subsample_w = value_subsample_mask_by_round(
            self.game_index, self.rounds, q_by_round, epoch, seed)
        n = len(self.value_subsample_w)
        return float(self.value_subsample_w.mean().item()) if n else 0.0

    def set_value_subsample_epoch_by_game(self, period: int, epoch: int, seed: int) -> float:
        """Wie `set_value_subsample_epoch`, aber auf Partie-Ebene (g2-b31,
        `margin_dist.value_subsample_mask_by_game`): jede Partie zaehlt mit allen Zeilen in
        genau jeder `period`-ten Epoche. Rueckgabe: Anteil der gezaehlten Zeilen."""
        from margin_dist import reconstruct_game_index, value_subsample_mask_by_game
        if getattr(self, "margin_eff_final", None) is None:
            raise ValueError("value subsample ohne Feld 'margin_eff_final' (MOSAIC_CACHE_MARGIN_DIST)")
        if self.game_index is None:
            self.game_index = reconstruct_game_index(self.rounds, self.margin_eff_final)
        self.value_subsample_w = value_subsample_mask_by_game(self.game_index, period, epoch, seed)
        n = len(self.value_subsample_w)
        return float(self.value_subsample_w.mean().item()) if n else 0.0

    def set_value_subsample_epoch(self, q: float, epoch: int, seed: int) -> float:
        """M1c: Maske des Margin-Wertverlusts fuer EINE Epoche anlegen (je Epoche neu).

        Der Partieindex wird beim ersten Aufruf aus der Zeilenreihenfolge rekonstruiert
        (`margin_dist.reconstruct_game_index`, der Cache traegt keine game_id) und
        gemerkt. `self.value_subsample_w` haengt `__getitem__`/`get_batch` hinter
        `margin_side_mix` an. Rueckgabe: Anteil der gezaehlten Zeilen."""
        from margin_dist import reconstruct_game_index, value_subsample_mask
        if getattr(self, "margin_eff_final", None) is None:
            raise ValueError("value subsample ohne Feld 'margin_eff_final' (MOSAIC_CACHE_MARGIN_DIST)")
        if self.game_index is None:
            self.game_index = reconstruct_game_index(self.rounds, self.margin_eff_final)
        self.value_subsample_w = value_subsample_mask(self.game_index, q, epoch, seed)
        n = len(self.value_subsample_w)
        return float(self.value_subsample_w.mean().item()) if n else 0.0

    def _open_planes_h5(self):
        """Öffnet lazy einen HDF5-Handle für Pro-Index-Planes-Zugriff -- NUR
        genutzt, wenn `MOSAIC_PLANES_LAZY=1` gesetzt ist (`_maybe_load_planes_eager`);
        Standardpfad ist seit 2026-07-31 `self._planes_eager_tensor` (siehe
        dort für die Begründung: lazy Pro-Index-Zugriff ist gemessen
        ~400.000x langsamer, kein Speichervorteil, der das rechtfertigt --
        3,6 GB/Split passen komfortabel ins RAM). Bleibt im Code für echt
        knappe RAM-Verhältnisse. Nur der Dateipfad steht in
        `self._planes_h5_path`, der offene Handle entsteht PRO PROZESS beim
        ersten Zugriff.

        Vorsicht bei künftigem `DataLoader(..., num_workers>0)` unter
        Windows: ein gepickeltes offenes `h5py.File` ist zwischen Prozessen
        nicht sicher teilbar. `__getstate__`/`__setstate__` unten lassen den
        Handle beim Pickeln (Worker-Start) bewusst aus, jeder Worker öffnet
        sich seinen eigenen -- aktuell nutzt `train.py` `num_workers=0`
        (Default, kein expliziter Wert), daher unkritisch, aber vorbereitet."""
        if self._planes_h5_file is None:
            import h5py
            self._planes_h5_file = h5py.File(self._planes_h5_path, "r")
        return self._planes_h5_file

    def _get_planes_tensor(self, idx):
        # RAM-Optimierung v20: uint8 bleibt bis NACH dem Device-Move erhalten
        # (train.py castet batchweise) -- spart 4x Collate-/Transfer-Volumen
        # gegenueber dem frueheren Per-Sample-`.float()`.
        # RAM-Optimierung v21 (Bitpacking): ist `self.bitpacked` True, liefert
        # dies ein FLACHES [419]-Byte-Sample statt [79,6,6] -- das Entpacken
        # passiert NICHT hier (pro Sample), sondern EINMAL pro Batch in
        # train.py (`unpack_planes_batch`, siehe Benchmark-Kommentar dort).
        if self._planes_eager_tensor is not None:
            return self._planes_eager_tensor[idx]
        hf = self._open_planes_h5()
        arr = hf[self._planes_dataset_name][idx]  # EIN Sample -- kein Voll-Array-Read
        return torch.from_numpy(arr)

    def __getstate__(self):
        """Siehe `_open_planes_h5` -- der offene h5py-Handle darf nicht mit-
        gepickelt werden, nur der Pfad überlebt."""
        state = self.__dict__.copy()
        state["_planes_h5_file"] = None
        return state

    def __setstate__(self, state):
        self.__dict__.update(state)

    def __getitem__(self, idx):
        base = (self.states[idx], self.policies[idx], self.values[idx], self.masks[idx],
                self.moon_order_targets[idx], self.policy_weights[idx], self.points_forecast[idx],
                self.rounds[idx],
                # K7 (2026-11-30): `ownership` (frueher hier) und
                # `endgame_margin`/`endgame_mask` (frueher hinter `wdl_outcome`)
                # sind mit ihren Koepfen entfallen.
                # Task #28 (PREREG_task28_aggression.md): Gegner-Punkteziel + Maske.
                self.opp_points_forecast[idx], self.opp_points_mask[idx],
                # Task #34: erneut additiv ANS ENDE angehaengt (gleiches
                # Muster) -- `values_wdl` (TD-geblendetes WDL-Trainingsziel)
                # + `wdl_outcome` (roher, ungeblendeter Ausgang fuer den
                # arm-uebergreifend vergleichbaren Brier-Score, siehe train.py).
                self.values_wdl[idx], self.wdl_outcome[idx],
                # Schema 19 (Task #35b, RANKING_CACHE_FIELDS): additiv ANS
                # ENDE, gleiches Muster -- Top-K Geschwister-Aktions-IDs +
                # Q-Werte + Verfuegbarkeits-/pol_w-Maske fuer den paarweisen
                # Policy-Ranking-Loss in train.py (`--ranking-loss-weight`).
                self.ranking_action_ids[idx], self.ranking_child_q[idx], self.ranking_mask[idx])
        # E2-Arm: NUR mit aktivem Feld als letztes Element angehaengt; ohne den
        # Knopf (`final_margin is None`) bleibt die Tupel-Form die bisherige.
        if self.final_margin is not None:
            base = base + (self.final_margin[idx],)
        # Ast M: NUR mit aktivem Feld, hinter `final_margin`, vor `value_weights`.
        if getattr(self, 'margin_eff_final', None) is not None:
            base = base + (self.margin_eff_final[idx], self.margin_now[idx])
        # M1b: NUR nach `prepare_margin_side_mix`, hinter `margin_now`, vor `value_weights`.
        if getattr(self, 'margin_side_mix', None) is not None:
            base = base + (self.margin_side_mix[idx],)
        # M1c: NUR nach `set_value_subsample_epoch`, hinter `margin_side_mix`.
        if getattr(self, 'value_subsample_w', None) is not None:
            base = base + (self.value_subsample_w[idx],)
        # g2-b49: NUR mit Lehrer-Form-Ziel, hinter `value_subsample_w`, vor `value_weights`.
        if getattr(self, 'margin_form_teacher_ref', None) is not None:
            base = base + (self.margin_form_teacher_ref[idx],)
        # par.5d: Wertgewicht NUR mit aktivem Feld, als allerletztes Element
        # (hinter `final_margin`); train.py trennt es zuerst ab.
        if self.value_weights is not None:
            base = base + (self.value_weights[idx],)
        # Task #11 Phase 2: bei encoder="2d" wird `planes` ALS ERSTES Element
        # vorangestellt -- `encoder="flat"` (Standard) behaelt exakt die
        # bisherige Tupel-FORM/-POSITION fuer Aufrufer, die den `encoder`-
        # Parameter nicht kennen. Der masks-INHALT (Element 4, `base[3]`) ist
        # seit RAM-Optimierung v21 aber ggf. bitgepackt (siehe `bitpacked`-
        # Doku im Klassen-Docstring) -- Konsumenten muessen `self.bitpacked`
        # pruefen, statt sich auf die Elementform zu verlassen.
        if self.encoder == "2d":
            return (self._get_planes_tensor(idx),) + base
        return base

    # Batchweises Holen (train.py --fast-loader, 2026-09-05). Anlass: die GPU
    # war beim v24-b04-Training zur Haelfte arbeitslos (Auslastung 5-42 %),
    # weil der DataLoader je Sample `__getitem__` (19 Tensoren) aufruft und
    # der Collate 256 x 19 Einzeltensoren stapelt -- rund 5.000 Python-
    # Aufrufe je Batch auf EINEM Kern. Hier schneidet EIN Index-Tensor jedes
    # Feld in einer C-Operation. Ergebnis ist per Konstruktion dasselbe wie
    # `torch.stack([self[i] for i in indices])` (Fancy-Indexing stapelt in
    # Index-Reihenfolge, Dtype bleibt) -- die Bitidentitaet gegen den
    # Bestandspfad belegt Fall E des Resume-Tests vom 2026-09-06
    # (Ergebnis in docs/working_rules.md; der Treiber ist am 2026-09-20 entfallen).
    _BATCH_FIELDS = ("states", "policies", "values", "masks", "moon_order_targets",
                     "policy_weights", "points_forecast", "rounds",
                     "opp_points_forecast", "opp_points_mask", "values_wdl", "wdl_outcome",
                     "ranking_action_ids", "ranking_child_q", "ranking_mask")

    def get_batch(self, indices):
        """Dasselbe Tupel wie `__getitem__`, aber fuer eine INDEX-LISTE gestapelt
        (Batch-Dimension vorn). Reihenfolge der Felder identisch zu
        `__getitem__`, `planes` bei encoder='2d' vorangestellt (gepackt, wie
        dort -- train.py entpackt batchweise)."""
        from torch.utils.data import default_collate
        idx = torch.as_tensor(indices, dtype=torch.long)

        def take(field):
            if torch.is_tensor(field) or isinstance(field, SparsePolicies):
                return field[idx]
            # Nicht-Tensor-Feld (sollte nicht vorkommen): exakt der Bestandsweg.
            return default_collate([field[int(i)] for i in idx.tolist()])

        base = tuple(take(getattr(self, name)) for name in self._BATCH_FIELDS)
        # E2-Arm: wie in `__getitem__`, nur mit aktivem Feld, als letztes Element.
        if self.final_margin is not None:
            base = base + (take(self.final_margin),)
        # Ast M: wie in `__getitem__`.
        if getattr(self, 'margin_eff_final', None) is not None:
            base = base + (take(self.margin_eff_final), take(self.margin_now))
        # M1b: wie in `__getitem__`.
        if getattr(self, 'margin_side_mix', None) is not None:
            base = base + (take(self.margin_side_mix),)
        # M1c: wie in `__getitem__`.
        if getattr(self, 'value_subsample_w', None) is not None:
            base = base + (take(self.value_subsample_w),)
        # g2-b49: wie in `__getitem__`.
        if getattr(self, 'margin_form_teacher_ref', None) is not None:
            base = base + (take(self.margin_form_teacher_ref),)
        # par.5d: wie in `__getitem__`, als allerletztes Element.
        if self.value_weights is not None:
            base = base + (take(self.value_weights),)
        if self.encoder == "2d":
            if self._planes_eager_tensor is not None:
                planes = self._planes_eager_tensor[idx]
            else:
                planes = torch.stack([self._get_planes_tensor(int(i)) for i in idx.tolist()])
            return (planes,) + base
        return base
