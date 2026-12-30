# -*- coding: utf-8 -*-
"""Schluessel EINER Korpusdatei fuer den Datei-Cache (Hebel 4).

Vorregistriert in `evaluations/PREREG_cache_build_time.md` par.6, abgenommen
in par.9. EIGENES Modul, aus zwei Gruenden: der Schluessel ist ein
abgeschlossener Vertrag mit genau einer Aufgabe, und `neural_net.py` liegt mit
165 KB laengst ueber der Groessen-Schwelle aus CLAUDE.md -- die Ratsche in
`tools/check_conventions.py` hat den Anbau dort zu Recht abgelehnt.

Die Konstanten kommen bewusst erst BEIM AUFRUF aus `neural_net`/`config`
(lokale Importe unten), nicht beim Import dieses Moduls: `INPUT_SIZE` haengt
an der Engine-Konfiguration, und der Schluessel muss dieselbe Bindungszeit
sehen wie die Bauschleife. Nebenbei vermeidet es den Ringschluss --
`neural_net` re-exportiert `per_file_cache_key`.
"""


def _special_planes_off_key() -> bool:
    """Liest `MOSAIC_SPECIAL_PLANES_OFF` fuer den Cache-Schluessel.

    Eigene kleine Funktion statt Import aus `neural_net`, weil dieses Modul
    bewusst importarm bleibt (siehe Kopf: `INPUT_SIZE` wird erst IN der
    Funktion importiert, damit der Schluessel nicht an der Import-Reihenfolge
    haengt). Dieselbe Semantik wie dort und wie in Rust: gesetzt und nicht "0".
    """
    import os
    v = os.environ.get("MOSAIC_SPECIAL_PLANES_OFF", "")
    return bool(v) and v != "0"


def _margin_dist_key() -> bool:
    """Liest `MOSAIC_CACHE_MARGIN_DIST` fuer BEIDE Cache-Schluessel.

    Ast M (`PREREG_entity_search_generations.md` par.4j, Stufe M0): der
    Margin-Verteilungs-Kopf braucht je Zustand die effektive Endmargin M* aus den
    GEKLEMMTEN `scores` (Gleichstand nach `winner` auf +-1,
    `corpus_dataset.effective_margin_of_step`) und die verbuchte Margin m_now
    (Differenz der angezeigten Punktestaende im Record-Zustand,
    `corpus_dataset.margin_now_of_step`). Kein Bestandsfeld traegt sie:
    die rohe Endmarge ist UNgeklemmt und laesst Gleichstaende bei 0.

    Gesetzt = die Bauschleife schreibt die Zusatzfelder `margin_eff_final` und
    `margin_now`. Nur ANGEHAENGT, wenn gesetzt, alle
    vorhandenen Bloecke und Monolithen behalten ihren Schluessel; aus der Umgebung
    gelesen, exakt "1"; train.py setzt ihn selbst aus `--value-head margin`.
    """
    import os
    return os.environ.get("MOSAIC_CACHE_MARGIN_DIST") == "1"


def _chip_memory_key() -> bool:
    """Liest `MOSAIC_CHIP_MEMORY_FEATURES` fuer BEIDE Cache-Schluessel (Ast C).

    `PREREG_entity_search_generations.md` par.4m: mit dem Knopf traegt jeder
    Block 30 Flachwerte mehr (Chip-Gedaechtnis, `engine/src/chip_memory.rs`).
    Der Marker versioniert die FORMEL (`_v1`), die
    Gleichlauf-Pruefung `chip_memory_features.chip_memory_key` bricht ab, wenn
    Knopf und `config.INPUT_SIZE` auseinanderlaufen. Nur ANGEHAENGT, wenn
    gesetzt: alle vorhandenen Bloecke behalten ihren Schluessel.
    """
    from chip_memory_features import chip_memory_key
    return chip_memory_key()


def _pending_stage_key() -> bool:
    """Liest `MOSAIC_PENDING_STAGE_FEATURES` fuer BEIDE Cache-Schluessel (g4).

    `PREREG_entity_input_sight_gaps.md` par.7a: mit dem Knopf traegt jeder Block 299
    Flachwerte mehr (Zwischenstufen-Block, `engine/src/pending_stage.rs`). Muster
    `_chip_memory_key`: Marker versioniert die FORMEL (`_v1`), die Gleichlauf-Pruefung
    `pending_stage_features.pending_stage_key` bricht ab, wenn Knopf und
    `config.INPUT_SIZE` auseinanderlaufen oder eine nicht gebaute Knopfpaarung
    gesetzt ist. Nur ANGEHAENGT, wenn gesetzt: alle vorhandenen Bloecke behalten ihren
    Schluessel.
    """
    from pending_stage_features import pending_stage_key
    return pending_stage_key()


def _margin_booked_key() -> bool:
    """Liest `MOSAIC_MARGIN_NOW_BOOKED` fuer BEIDE Cache-Schluessel (par.6c).

    Mit dem Knopf traegt jeder Block 2 Flachwerte mehr (offene Rundenabrechnung,
    `engine/src/margin_booked.rs`) und das Feld `margin_now` (unter
    `MOSAIC_CACHE_MARGIN_DIST=1`) m_now MIT Buchung. Muster `_chip_memory_key`:
    Marker versioniert die FORMEL (`_v1`), die Gleichlauf-Pruefung
    `margin_booked_features.margin_booked_key` bricht ab, wenn Knopf und
    `config.INPUT_SIZE` auseinanderlaufen. Nur ANGEHAENGT, wenn gesetzt.
    """
    from margin_booked_features import margin_booked_key
    return margin_booked_key()


def _tiling_cell_policy_key() -> bool:
    """Liest `MOSAIC_TILING_CELL_POLICY` fuer BEIDE Cache-Schluessel (S1 des Netz-Tilings).

    `PREREG_entity_net_tiling.md` par.4i-b Punkt 3: Tiling-Records mit
    `tiling_choice.chooser == "s0"` und Platzierungsschritt bekommen ein Policy-Ziel
    (One-hot auf die Zell-ID 415..450, Maske = legale Zell-IDs, `pol_w = 1`;
    `corpus_dataset.tiling_cell_policy_target`), ebenso Records mit `chooser == "s2"`
    (par.4i S2: volle completed-Q-Verteilung ueber die Zell-IDs,
    `corpus_dataset.tiling_cell_policy_distribution`). Die S2-Lesart gehoert zur ersten
    Fassung des Markers `tilingcellpolicy_v1`: beide entstanden im selben
    Zusammenfuehrungs-Stand (2026-12-07); davor stand der Marker in keinem Stand von `main`. Aendert `policies`, `masks` und
    `policy_weights` im Block, also beide Schluessel. Exakt "1", nichts sonst; nur
    dann ein Marker. Aus der Umgebung gelesen, kein Parameter (Holschuld,
    `test_cache_key_knobs_are_env_coupled.py`).
    """
    import os
    return os.environ.get("MOSAIC_TILING_CELL_POLICY") == "1"


def _chip_stage_key() -> bool:
    """Liest `MOSAIC_CHIP_STAGE_FEATURES` fuer BEIDE Cache-Schluessel (S3, Eingangsblock
    "offene Chip-Stufe", `PREREG_entity_net_tiling.md` par.4i-h-7), mit Gleichlauf-Pruefung
    gegen `config.INPUT_SIZE` (`chip_stage_features.chip_stage_key`). Muster `_chip_memory_key`.
    Zusammen mit `MOSAIC_CHIP_POLICY` zerlegt der Cache-Bau Chips-Records in Teilschritt-Zeilen
    (`chip_policy_target.chip_substep_rows`); beide Marker stehen dann im Schluessel."""
    from chip_stage_features import chip_stage_key
    return chip_stage_key()


def _chip_policy_key() -> bool:
    """Liest `MOSAIC_CHIP_POLICY` fuer BEIDE Cache-Schluessel (S3 des Netz-Tilings).

    `PREREG_entity_net_tiling.md` par.4i-h-7: Tiling-Records mit `chooser == "s0"` und
    Chip- oder Aufhoer-Schritt bekommen ein Policy-Ziel ueber die IDs 451..466 sowie
    die Reihen-IDs und `1` (`chip_policy_target.chip_policy_distribution`, `pol_w = 1`).
    Aendert `policies`, `masks` und `policy_weights` im Block, also beide Schluessel; der
    Knopf setzt ausserdem `config.NUM_ACTIONS` 451 -> 467 (steht ohnehin im Schluessel).
    Exakt "1", nichts sonst; aus der Umgebung gelesen, kein Parameter (Holschuld,
    `test_cache_key_knobs_are_env_coupled.py`).
    """
    import os
    return os.environ.get("MOSAIC_CHIP_POLICY") == "1"


def _no_solver_inputs_key() -> bool:
    """Liest `MOSAIC_NO_SOLVER_INPUTS` fuer BEIDE Cache-Schluessel (S4-Eingangsvariante).

    `PREREG_entity_net_tiling.md` par.4i-f: der Encoder laesst die 92 Loeser-Werte weg
    (`config.SOLVER_INPUT_VALUES`), der Flachvektor ist 796 statt 888 Werte breit. Die Breite
    steht ohnehin als `str(INPUT_SIZE)` im Schluessel; der Marker steht trotzdem da, damit der
    Unterschied lesbar ist, und mit einer Gleichlauf-Pruefung: Knopf und `config.NO_SOLVER_INPUTS`
    (beim Import gebunden) muessen uebereinstimmen, sonst truege der Schluessel Vektoren der
    anderen Breite. Exakt "1", nichts sonst; aus der Umgebung gelesen, kein Parameter.
    """
    import os
    active = os.environ.get("MOSAIC_NO_SOLVER_INPUTS") == "1"
    from config import NO_SOLVER_INPUTS
    if active != NO_SOLVER_INPUTS:
        raise RuntimeError(
            "MOSAIC_NO_SOLVER_INPUTS=%s, aber config.NO_SOLVER_INPUTS=%s: Knopf VOR dem "
            "Prozessstart setzen (config bindet die Breite beim Import)."
            % ("1" if active else "aus", NO_SOLVER_INPUTS)
        )
    return active


def _mask_dice_phase_value_key() -> bool:
    """Liest `MOSAIC_MASK_DICE_PHASE_VALUE` fuer BEIDE Cache-Schluessel (Klasse W).

    `PREREG_asymmetric_selfplay.md` par.5d (Eroeffnungs-Wuerfel): Records aus der
    Wuerfelphase (`dice_phase: true`, beide Seiten) bekommen KEIN Wertziel. Mit
    Knopf schreibt die Bauschleife das Zusatzfeld `value_weights` (0 auf diesen
    Records, sonst 1), train.py nimmt es in den Gewichtsweg der Wertverluste. Das
    aendert den BLOCK-Inhalt, also beide Schluessel
    (`feedback_feature_knob_belongs_in_both_cache_keys`). Exakt "1", nichts sonst;
    nur dann ein Marker, ohne Knopf bleibt jeder vorhandene Schluessel.
    """
    import os
    return os.environ.get("MOSAIC_MASK_DICE_PHASE_VALUE") == "1"


BOOTSTRAP_SOURCES = ("margin",)
# par.19.4 (Arm v35-b14): Bestandswert des TD-Blends (bis 2026-10-08 die
# Konstante `neural_net.TD_LAMBDA = 0.5`). Ohne MOSAIC_TD_LAMBDA genau dieser
# Wert -- `str(0.5)` steht seit jeher in beiden Schluesseln, der Bestand
# bleibt also bitgleich.
TD_LAMBDA_DEFAULT = 0.5


def _canonical_number(value: float) -> str:
    """Kanonischer Marker-String einer Zahl: `repr(float)` ohne ein
    abschliessendes ".0" ("20" statt "20.0", "0.5", "12.5"), damit "0.50" und
    "0.5" denselben Schluessel bekommen und zwei Werte zwei."""
    canonical = repr(float(value))
    if canonical.endswith(".0"):
        canonical = canonical[:-2]
    return canonical


def _parse_number(raw: str, name: str, *, low: float, high: float | None,
                  low_inclusive: bool, rule: str) -> str:
    """Prueft eine Zahl aus der Umgebung und gibt sie kanonisch zurueck.
    `rule` ist der Klartext der erlaubten Menge fuer die Fehlermeldung."""
    import math
    try:
        value = float(raw)
    except ValueError:
        value = float("nan")
    ok = math.isfinite(value) and (value >= low if low_inclusive else value > low)
    if high is not None:
        ok = ok and value <= high
    if not ok:
        raise ValueError(f"{name}={raw!r} ungueltig -- erlaubt: {rule}.")
    return _canonical_number(value)


def _bootstrap_margin_scale_key() -> str | None:
    """Skala b des Margen-Bootstraps fuer BEIDE Cache-Schluessel.

    `PREREG_v35_window.md` par.14 (Arm v35-b04): Bootstrap im WDL-Wertziel ist
    sigmoid(Endmarge / b) mit der realisierten Endmarge aus Sicht des Ziehers
    (`margin_bootstrap.margin_bootstrap_value`). Aendert `values_wdl` im
    BLOCK, also beide Schluessel. Dieselbe Funktion liest die Bauschleife.

    Rueckgabe: `None` = Bestand (Netz-Rollout `bootstrap_value`), sonst b als
    kanonischer String (Marker `bootstrapmargin_b<b>_v1`; "20" und "20.0" sind
    derselbe Schluessel). Harte Fehler statt stillem Default: unbekannte oder
    zurueckgebaute Quelle, fehlende oder ungueltige Skala, Skala ohne Quelle und
    jeder Parameter des zurueckgebauten Trajektorien-Bootstraps.
    """
    import os
    from retired_towers import RETIRED_BOOTSTRAP_ENV
    source = (os.environ.get("MOSAIC_BOOTSTRAP_SOURCE") or "").strip().lower()
    raw_scale = (os.environ.get("MOSAIC_BOOTSTRAP_MARGIN_SCALE") or "").strip()
    for name in RETIRED_BOOTSTRAP_ENV:
        if (os.environ.get(name) or "").strip():
            raise ValueError(f"{name} ist gesetzt, aber der Trajektorien-Bootstrap ist zurueckgebaut.")
    if not source:
        if raw_scale:
            raise ValueError(
                f"MOSAIC_BOOTSTRAP_MARGIN_SCALE={raw_scale!r} ist gesetzt, aber "
                "MOSAIC_BOOTSTRAP_SOURCE nicht -- ohne 'margin' waere der Parameter wirkungslos.")
        return None
    if source not in BOOTSTRAP_SOURCES:
        raise ValueError(
            f"MOSAIC_BOOTSTRAP_SOURCE={source!r} unbekannt -- erlaubt sind {BOOTSTRAP_SOURCES} "
            "(ungesetzt = Bestand, Netz-Rollout bootstrap_value).")
    return _parse_number(raw_scale, "MOSAIC_BOOTSTRAP_MARGIN_SCALE", low=0.0, high=None,
                         low_inclusive=False,
                         rule="bei MOSAIC_BOOTSTRAP_SOURCE=margin Pflicht, endliche Zahl > 0 (Punkte)")


def td_lambda_from_env() -> float:
    """`MOSAIC_TD_LAMBDA` (par.19.4, Arm v35-b14): Gewicht des Bootstraps im
    TD-Blend `TD_LAMBDA * Bootstrap + (1 - TD_LAMBDA) * Ausgang`, bis
    2026-10-08 die Konstante `neural_net.TD_LAMBDA = 0.5`.

    Gelesen EINMAL beim Import von `neural_net` (dort `TD_LAMBDA =
    td_lambda_from_env()`); alle Verbraucher (Bauschleife, beide Schluessel,
    train.py, Trainings-Manifest) lesen den Namen von dort und sehen damit
    denselben Wert. Ungesetzt oder leer: `TD_LAMBDA_DEFAULT` (0.5, Bestand
    bitgleich). Sonst endliche Zahl in (0, 1]; 0 ist verboten, weil
    `train.py::_destretch_wdl_target` durch TD_LAMBDA teilt. Harter Fehler
    statt stillem Rueckfall.
    """
    import os
    raw = (os.environ.get("MOSAIC_TD_LAMBDA") or "").strip()
    if not raw:
        return TD_LAMBDA_DEFAULT
    return float(_parse_number(raw, "MOSAIC_TD_LAMBDA", low=0.0, high=1.0, low_inclusive=False,
                               rule="endliche Zahl in (0, 1]"))


def td_lambda_marker(td_lambda: float) -> str | None:
    """Marker-Teil fuer BEIDE Schluessel: None beim Bestandswert 0.5, sonst
    "tdlambda<wert>" (kanonisch). Bekommt den WIRKSAMEN Wert (den Namen
    `TD_LAMBDA` aus `neural_net`), nicht die Umgebung -- so koennen Marker und
    Bauschleife nicht auseinanderlaufen. Der Wert steht zusaetzlich seit jeher
    als `str(TD_LAMBDA)` im Material; der Marker macht die Abweichung vom
    Bestand im Material lesbar, wie bei den anderen Arm-Knoepfen."""
    if float(td_lambda) == TD_LAMBDA_DEFAULT:
        return None
    return "tdlambda" + _canonical_number(td_lambda)


def squared_policy_cache_requested() -> bool:
    """`MOSAIC_POLICY_TARGET_SQUARED=1`: ein VORHANDENER Fenster-Cache aus der Zeit vor 2026-12-30, dessen Policy-Ziel noch
    quadriert ist, darf gelesen werden. Zweck: ein Arm, der sich von einem damals trainierten Netz nur in EINEM Punkt
    unterscheiden soll (`PREREG_factory_permutation_augmentation.md` par.5a). Gebaut werden kann damit nichts, denn der
    Code erzeugt das quadrierte Ziel nicht mehr ([`refuse_squared_policy_build`]: Bauschleife in `corpus_dataset.py`, Fuegen
    in `tools/build_cache_parallel.py`). Der Schluessel eines Datei-Blocks bleibt berechenbar; `checkpoint_val_eval.py::
    file_row_ranges` fragt damit nur, ob ein Block liegt, und liest daraus kein Policy-Ziel."""
    import os
    return os.environ.get("MOSAIC_POLICY_TARGET_SQUARED") == "1"


def refuse_squared_policy_build(what: str) -> None:
    if squared_policy_cache_requested():
        raise SystemExit(f"❌ MOSAIC_POLICY_TARGET_SQUARED=1 erlaubt nur das LESEN eines alten Caches, hier wuerde gebaut: {what}. "
                         f"Der heutige Code baut das ungeschaerfte Ziel; unter dem alten Schluessel waere das falsch.")


def per_file_cache_key(basename: str, *, file_size: int, value_target_variant: str, encoder: str,
                       bootstrap_native: bool) -> str:
    """Schluessel EINER Korpusdatei (PREREG_cache_build_time.md par.6, Hebel 4).

    **`file_size` (Code-Review 2026-09-26 #23b, eingebaut beim Wechsel g2 -> g3 am
    2026-12-11):** die Groesse der Korpusdatei in Bytes steht UNBEDINGT im Material
    (`|fsize_v1=<bytes>`). Vorher war der Schluessel rein namensbasiert: eine ersetzte
    Datei gleichen Namens (Nachlauf eines abgebrochenen Chunks, neu erzeugter Tail)
    traf still den Block der alten Datei. Die Groesse ist kein Inhalts-Hash, faengt
    aber den praktischen Fall (anderer Inhalt, andere Laenge) fuer einen `stat`.
    Der Preis ist gewollt und war der Grund fuer den Zeitpunkt: alle vorhandenen
    Bloecke sind unter dem neuen Schluessel nicht mehr adressierbar; beim
    Generationswechsel werden sie ohnehin neu gebaut (NUM_ACTIONS 451). Pflichtparameter
    ohne Default, damit kein Aufrufer ihn still weglaesst; die Groesse liest
    `tools/build_cache_incremental.py::_block_path` per `os.path.getsize`.

    EIGENER NAMENSRAUM, nicht der Fenster-Schluessel: dieser hier deckt nur
    ab, was den INHALT eines Datei-Blocks bestimmt. Was das FENSTER bestimmt
    -- welche Dateien, das Traeger-Manifest als Ganzes, der Train/Val-Split --
    steht bewusst NICHT drin, denn genau daran haengt heute jeder Datei-Block
    unnoetig mit: ein neues Fenster verwirft sonst Bloecke, deren Inhalt sich
    nicht geaendert hat.

    **DER TRAEGERSTATUS IST SEIT 2026-08-31 NICHT MEHR TEIL DES SCHLUESSELS**
    (Nutzer-Auftrag). Vorher war er "die eine Stelle, an der das Manifest doch
    einfliesst" -- und genau das war teuer: er aenderte den BLOCK-INHALT
    (`pol_w` wurde beim Bauen auf 0 gesetzt), also entwertete jeder
    Traeger-Wechsel den gesamten Bestand. Beim v23-Fenster waeren das rund
    2.600 Bloecke gewesen, obwohl sich an den DATEN nichts aendert.

    Neue Aufteilung: der Block ist **traegeragnostisch** -- er traegt `pol_w`
    nach der datei-inhaerenten Regel (Drafting/Tiling/`policy_target_valid`)
    --, und die Traeger-Maske wird beim ZUSAMMENFUEGEN des Fensters angewandt
    (`build_cache_parallel.merge(..., mask_parts=...)`). Damit ist der
    Traegerstatus eine FENSTER-Eigenschaft wie die Dateiliste, also genau
    dort, wo der Kopf dieser Datei ihn ohnehin verortet.

    **Warum das den Bestand NICHT entwertet:** das Material behaelt das
    Literal `|carrier=1`. Alle vorhandenen Bloecke sind ohne Manifest gebaut,
    also mit `carrier=1` -- ihre Hashes bleiben exakt dieselben. Ein etwaiger
    Alt-Block mit `carrier=0` traegt einen Hash, den diese Funktion nie mehr
    erzeugt: er wird nicht falsch gelesen, sondern gar nicht mehr adressiert.

    `bootstrap_native` (2026-08-27, PREREG_heuristic_v2_long_rows.md par.3b.3
    Punkt 3) ist nach derselben Regel gebaut: der AUFGELOESTE Status DIESER
    Datei, nicht die Blockliste. Er ist eine ZIELDEFINITION -- er entscheidet,
    ob in `values_wdl` der rohe oder der Platt-entstauchte Bootstrap steckt,
    und das wird VOR dem Caching eingerechnet. Ohne ihn traefe ein Lauf nach
    der Semantik-Umkehr ("nativ ist Default") still die Bestands-Bloecke mit
    den ENTSTAUCHTEN hv2-Zielen. Bildung beim Aufrufer:
    `not basename.startswith(neural_net.LEGACY_STRETCHED_PREFIXES)`.

    Alles Uebrige ist per Datei wirksam und steht darum hier: Schema- und
    Aktionszahlen, Form des Policy-Ziels, TD_LAMBDA, Value-Ziel-Variante, Encoder,
    Bitpacking, ignore_ptv, f32,
    Arm-K-Bootstrap-Kohaerenz.
    """
    # LOKALE Importe wie in `MosaicDataset.__init__` (dort Zeile "from config
    # import INPUT_SIZE"): `INPUT_SIZE` haengt an der Engine-Konfiguration und
    # ist modulweit bewusst nicht gebunden, `hashlib` wird ebenfalls erst dort
    # geholt. Beides hier nachzubauen statt oben zu importieren haelt die
    # Bindungszeit identisch -- sonst koennte der Schluessel eine andere
    # INPUT_SIZE sehen als die Bauschleife.
    from config import INPUT_SIZE, FEATURE_FORMULA_VERSION
    import hashlib
    import os
    # LAZY, nicht oben: `neural_net` re-exportiert diesen Namen, ein Import auf
    # Modulebene waere ein Ringschluss. Und er ist inhaltlich richtig hier --
    # so sieht der Schluessel dieselben Werte wie die Bauschleife im selben
    # Prozess, statt einen Stand von der Importzeit einzufrieren.
    import neural_net as _nn

    NUM_ACTIONS = _nn.NUM_ACTIONS
    VALUE_SCHEMA_VERSION = _nn.VALUE_SCHEMA_VERSION
    TD_LAMBDA = _nn.TD_LAMBDA
    _IGNORE_PTV = _nn._IGNORE_PTV
    import corpus_dataset as _cd
    _cache_f32_active = _cd._cache_f32_active

    material = (
        "filecache_v1|" + basename
        + "|" + str(INPUT_SIZE) + "|" + str(NUM_ACTIONS) + "|" + str(VALUE_SCHEMA_VERSION)
        # wie im Fenster-Schluessel (`corpus_dataset.py`): Policy-Ziel nicht mehr quadriert (vorher "2.0")
        + "|policy_raw_v1|" + str(TD_LAMBDA)
        + "|" + str(value_target_variant) + "|" + str(encoder)
        # Ablations-Schalter der Spezialfeld-Kanaele (PREREG_special_tile_yield.md
        # par.6 P1, Arm v29-b02). MUSS im Schluessel stehen: b02 trainiert auf
        # DEMSELBEN Fenster und DEMSELBEN Seed wie b01, nur mit zwei Kanaelen
        # weniger. Ohne den Schluesselanteil lieferten die Bloecke aus dem
        # b01-Lauf stillschweigend die eingeschalteten Kanaele, und die Ablation
        # haette exakt denselben Eingang gemessen wie der Arm, gegen den sie
        # antritt. Dieselbe Fehlerklasse hat am 2026-09-09 2.680 tote Bloecke
        # erzeugt (docs/pitfalls.md). Nur angehaengt, wenn gesetzt -- so bleibt
        # der Hash aller vorhandenen Bloecke unveraendert.
        + ("|specialoff" if _special_planes_off_key() else "")
        # Literal statt Parameter (2026-08-31, Begruendung im Kopf): haelt den
        # Hash aller vorhandenen Bloecke stabil, waehrend der Traegerstatus aus
        # dem Block-Inhalt herauswandert.
        + "|carrier=1"
        + "|bsnative=" + ("1" if bootstrap_native else "0")
        + "|rounds_v1+own_v1"
    )
    if encoder == "2d":
        # Die Kanalzahl bestimmt den INHALT jedes Datei-Blocks (Breite des
        # planes-Datasets UND, seit den Spezialfeld-Kanaelen, das Packlayout).
        # Sie stand bis 2026-08-27 in KEINER Key-Komponente -- `str(encoder)`
        # ist nur "2d" und bleibt bei 77 wie bei 79 gleich. Ein 79er-Lauf
        # haette damit die 77er-Bloecke des Bestands wiederverwendet.
        material += f"|planes{_nn.NUM_PLANES_CHANNELS}_bin{_nn.NUM_BINARY_PLANES_CHANNELS}"
    # Konjunktions-/Reachability-Marker (`|conj_v2` usw.) entfallen 2026-12-21: sie
    # standen nur unter `conjunction_head=True`, bei False blieb das Material gleich.
    material += "|nopack_v1" if os.environ.get("MOSAIC_CACHE_NOPACK") == "1" else "|bitpack_v1"
    if _IGNORE_PTV:
        material += "|ignore_ptv_v1"
    if _cache_f32_active():
        material += "|f32_v1"
    # Arm K (PREREG_heuristic_v2_long_rows.md par.3b.3): wirkt je Record im
    # WDL-Ziel, also je DATEI -- gehoert damit in diesen Namensraum genauso
    # wie in den Fenster-Schluessel. Gleiche Quelle wie die Bauschleife
    # (corpus_dataset), damit Schluessel und Bauweg nicht auseinanderlaufen.
    _bs_coherence = _cd._bootstrap_coherence_mode()
    if _bs_coherence != "off":
        material += "|bscoh_" + _bs_coherence + "_v1"
    # `moon_target_source=played` (par.12.1 Arm b04) ist am 2026-12-21 zurueckgebaut: der Marker
    # `|moontarget_played_v1` entfaellt, `label` hatte nie einen Marker (Bestands-Hash unveraendert).
    # Merkmals-FORMEL und Merkmals-QUELLE (2026-09-17, Nutzer-Entscheid Weg (1)
    # aus PREREG_rust_data_layer.md par.9a). UNBEDINGT angehaengt, anders als die
    # Arm-Schalter oben -- und das ist der gewollte Preis: alle vorhandenen
    # Bloecke sind unter dem neuen Schluessel nicht mehr adressierbar. Der Neubau
    # faellt fuer den Arm v29-b07 mit dem INPUT_SIZE-Wechsel ohnehin an.
    #
    # Warum BEIDE Teile: die VERSION trennt alte von neuer Formel (ein Block aus
    # der Zeit vor dem A2-Phantom-Fix traegt andere `cell_reachable_mask`- und
    # `col_f_max`-Werte), die QUELLE trennte, solange es ihn gab,
    # den zurueckgebauten Python-Merkmalsbauer ab (der Teil bleibt im Material).
    # Beides gehoert in BEIDE Schluessel: der Block traegt die Planes, das Fenster
    # den Monolithen (`feedback_feature_knob_belongs_in_both_cache_keys`).
    material += "|featfmt_" + str(FEATURE_FORMULA_VERSION)
    # Einziger Merkmalsbauer ist Rust; der Teil bleibt wortgleich, damit die Schluessel gleich bleiben.
    material += "|featsrc_rust"
    # Formel 2 (par.4i-h-11): Zusatz nur unter Formel 2, unter Formel 1 bleibt der Schluessel byte-gleich.
    from feature_formula import formula_cache_suffix
    material += formula_cache_suffix()
    # Ast M: Zusatzfelder `margin_eff_final`/`margin_now` im Block. Nur ANGEHAENGT, wenn gesetzt.
    if _margin_dist_key():
        material += "|margindist_v1"
    # Ast C (par.4m): Chip-Gedaechtnis im Flachvektor (`_chip_memory_key`). Nur
    # ANGEHAENGT, wenn gesetzt -- der Hash jedes vorhandenen Blocks bleibt.
    if _chip_memory_key():
        material += "|chipmemory_v1"
    # g4: Zwischenstufen-Block im Flachvektor (`_pending_stage_key`). Nur ANGEHAENGT,
    # wenn gesetzt -- der Hash jedes vorhandenen Blocks bleibt.
    if _pending_stage_key():
        material += "|pendingstage_v1"
    # par.6c: offene Rundenabrechnung im Flachvektor und in `margin_now`
    # (`_margin_booked_key`). Nur ANGEHAENGT, wenn gesetzt -- der Hash jedes
    # vorhandenen Blocks bleibt.
    if _margin_booked_key():
        material += "|marginbooked_v1"
    # Klasse W: die S-Maske (MOSAIC_AGGR_OWN_Q_EPS) ist zurueckgebaut; eine
    # gesetzte Variable bricht ab. Die W-Maske (MOSAIC_MASK_DICE_TRIGGER) ist am
    # 2026-12-21 zurueckgebaut (retired_towers.retired_env_error).
    from retired_arms import require_aggr_own_q_eps_unset
    require_aggr_own_q_eps_unset()
    # S1 des Netz-Tilings (PREREG_entity_net_tiling.md par.4i-b): Policy-Ziel auf den
    # S0-Platzierungsschritten (policies, masks, policy_weights im Block). Nur
    # ANGEHAENGT, wenn gesetzt.
    if _tiling_cell_policy_key():
        material += "|tilingcellpolicy_v1"
    # S3 des Netz-Tilings (par.4i-h-7): Chip-/Aufhoer-Ziel (policies, masks, policy_weights).
    if _chip_policy_key():
        material += "|chippolicy_v1"
    # S3 Eingangsblock offene Chip-Stufe (par.4i-h-7): 36 Werte ganz hinten (und mit dem
    # Chip-Knopf die Teilschritt-Zeilen). Nur ANGEHAENGT, wenn gesetzt.
    if _chip_stage_key():
        material += "|chipstage_v1"
    # S4-Eingangsvariante (PREREG_entity_net_tiling.md par.4i-f): Flachvektor ohne die
    # 92 Loeser-Werte. Nur ANGEHAENGT, wenn gesetzt -- der Hash jedes vorhandenen Blocks bleibt.
    if _no_solver_inputs_key():
        material += "|nosolverinputs_v1"
    # par.5d: Wertmaske der Wuerfelphase (Zusatzfeld `value_weights` im Block).
    if _mask_dice_phase_value_key():
        material += "|maskdicephasevalue_v1"
    # par.14 (Arm v35-b04): Margen-Bootstrap, Skala b im Marker. Nur ANGEHAENGT,
    # wenn gesetzt.
    _margin_scale = _bootstrap_margin_scale_key()
    if _margin_scale is not None:
        material += "|bootstrapmargin_b" + _margin_scale + "_v1"
    # par.19.4 (Arm v35-b14): MOSAIC_TD_LAMBDA. Der wirksame Wert steht seit
    # jeher als str(TD_LAMBDA) oben im Material; der Marker kommt nur bei
    # Abweichung vom Bestand 0.5 dazu, der Hash jedes vorhandenen Blocks bleibt.
    _td_marker = td_lambda_marker(TD_LAMBDA)
    if _td_marker is not None:
        material += "|" + _td_marker + "_v1"
    # Code-Review #23b: Dateigroesse UNBEDINGT angehaengt (Begruendung im Kopf).
    if isinstance(file_size, bool) or not isinstance(file_size, int) or file_size < 0:
        raise ValueError(f"per_file_cache_key: file_size muss eine Bytezahl >= 0 sein, nicht {file_size!r}")
    material += "|fsize_v1=" + str(file_size)
    return hashlib.md5(material.encode()).hexdigest()[:12]
