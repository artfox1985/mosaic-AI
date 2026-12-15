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
        # Erst hier importiert (nicht am Modulkopf): beide Module greifen auf
        # Namen aus diesem Modul zu, ein Import am Kopf waere ein Zyklus.
        from corpus_build import build_record_arrays, pack_storage_arrays
        from corpus_cache_io import (attach_built_arrays, init_field_slots, load_window_cache,
                                     resolve_cache_path, write_window_cache)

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
        # Felder, die nur bei aktivem Knopf oder durch eine spaetere Methode
        # einen Wert bekommen (None = Tupel-Form von `__getitem__` unveraendert).
        init_field_slots(self)
        # Schalter EINMAL je Bau gelesen, dieselbe Quelle wie die Cache-Schluessel:
        # E2 (Endmarge), Ast M (Margin-Verteilung), g3 Faktor C (Wurzel-Momente),
        # Klasse S/W (Policy-Masken der asymmetrischen Records), S1 des Netz-Tilings
        # (Zell-Ziel auf S0-Platzierungsschritten), par.5d (Wertmaske Wuerfelphase).
        from file_cache_key import _final_margin_key
        final_margin_active = _final_margin_key()
        from file_cache_key import _margin_dist_key
        margin_dist_active = _margin_dist_key()
        from file_cache_key import _root_margin_moments_key
        root_margin_active = _root_margin_moments_key()
        from file_cache_key import _aggr_own_q_eps_key, _mask_dice_trigger_key
        _aggr_eps_raw = _aggr_own_q_eps_key()
        aggr_own_q_eps = None if _aggr_eps_raw is None else float(_aggr_eps_raw)
        mask_dice_trigger = _mask_dice_trigger_key()
        from file_cache_key import _tiling_cell_policy_key
        tiling_cell_policy = _tiling_cell_policy_key()
        from file_cache_key import _mask_dice_phase_value_key
        value_weights_active = _mask_dice_phase_value_key()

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
        # g2-b49/g2-b62: voller Fenster-Schluessel nach aussen sichtbar, fuer die gespeicherte
        # Lehrer-Tabelle (margin_form_teacher.attach_teacher_form). Reine Zuweisung; der
        # Schluessel selbst und alle Pfade bleiben unveraendert.
        self.window_cache_key_full = _wk.key_full
        # Cache-Pfad (Override, `--cache-file`, Namenspfad-Waechter): siehe
        # `corpus_cache_io.resolve_cache_path`. `cache_file_info` ist nur unter
        # `--cache-file` gesetzt (Selbstauskunft fuer das Trainings-Manifest).
        cache_path_h5, self.cache_file_info = resolve_cache_path(
            data_dir, _wk.key, _wk, files,
            cache_path_override=cache_path_override, cache_file=cache_file)
        # Nach aussen sichtbar fuer den parallelen Bau
        # (PREREG_cache_build_time.md Hebel 1): die Worker bauen je eine
        # Datei-Teilmenge und geben nur DIESEN Pfad zurueck, statt die
        # Arrays durch die Prozess-Pipe zu schicken -- beim vollen Korpus
        # waeren das ueber 11 GB. Reine Zuweisung, kein Kontrollfluss.
        self.cache_path_h5 = cache_path_h5

        if os.path.exists(cache_path_h5):
            # HDF5 Cache laden
            print(f"📦 Lade HDF5-Cache ({len(files)} Dateien)...")
            t0 = time.time()
            load_window_cache(self, cache_path_h5,
                              final_margin_active=final_margin_active,
                              margin_dist_active=margin_dist_active,
                              root_margin_active=root_margin_active,
                              value_weights_active=value_weights_active)
            print(f"Datensatz geladen: {len(self.states)} Züge. "
                  f"(Features pro Zug: {self.states.shape[1]}) — {time.time()-t0:.1f}s")

        else:
            print(f"Lade Daten aus {len(files)} Dateien...")
            t0 = time.time()
            # Bauschleife und Packen: `corpus_build`. TD_LAMBDA wird hier zur
            # Aufrufzeit aus diesem Modul gelesen (ein Patch darauf wirkt).
            arrays, self.trajectory_bootstrap_counts = build_record_arrays(
                files, encoder=self.encoder, value_target_variant=value_target_variant,
                moon_target_source=moon_target_source,
                policy_carrier_set=_wk.policy_carrier_set, carrier_prefixes=_wk.carrier_prefixes,
                block_mode=cache_path_override is not None, td_lambda=TD_LAMBDA,
                final_margin_active=final_margin_active, margin_dist_active=margin_dist_active,
                root_margin_active=root_margin_active, value_weights_active=value_weights_active,
                aggr_own_q_eps=aggr_own_q_eps, mask_dice_trigger=mask_dice_trigger,
                tiling_cell_policy=tiling_cell_policy)
            self.bitpacked = pack_storage_arrays(arrays, _wk.cache_nopack)

            print(f"Datensatz geladen: {len(arrays['states'])} Züge. "
                  f"(Features pro Zug: {arrays['states'].shape[1]}) — {time.time()-t0:.1f}s")
            print(f"💾 Speichere HDF5-Cache...")
            write_window_cache(cache_path_h5, arrays, bitpacked=self.bitpacked, wk=_wk)
            print(f"✅ Cache gespeichert: {cache_path_h5} (Fenster-Schluessel {_wk.key})")
            attach_built_arrays(self, arrays, cache_path_h5, bitpacked=self.bitpacked)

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
