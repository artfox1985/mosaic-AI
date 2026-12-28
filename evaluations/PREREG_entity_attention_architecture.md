<!-- STATUS: ENTSCHIEDEN | Frage: Schlaegt ein Attention-Netz ueber die Brettzellen als ADDITIVER zweiter Netzpfad ein gleich grosses, gleich trainiertes 2D-Netz (Grundlage der suchfreien PPO-Linie)? | Beleg: POSITIV (par.11): Arena @400 fs_entity gegen fs_2d, gepoolter Block-z +6,05 ueber 80 Bloecke, beide Seeds positiv (+3,12/+5,63), 474:326 Partien. Stufe 1 GO (par.9). Diagnose gegen Tessa (par.12): kalt klar darunter, 22:58, Block-z -5,46. Seitenarm T: Pilot T-V 1 von 20 (par.13), kein eigener Bau, Tiling lernt PPO. tract 0.23 auf Branch, Nutzer-Entscheid. -->

# Vorregistrierung: Entity-Attention-Architektur als paralleler Netzpfad

**Angelegt 2026-11-21, VOR jedem Bau und jeder Messung.** Nach dem Projektabschluss (Tessa =
v35-b16, `evaluations/STATUS.md` Z. 31) als Frage nach einem qualitativ neuen Weg. Nichts in
dieser Datei ist gebaut; alles in par.3 und par.5 ist PLAN ("wuerde"), nicht Zustand.

**Belegkonvention (REGEL 0).** `[GEPRUEFT]` = in dieser Sitzung an der genannten Stelle gelesen.
`[UEBERNOMMEN]` = aus einem Prereg-Kopf, Recherche-Dokument oder `archive/history.md`
uebernommen, nicht am Primaerartefakt nachgeprueft. `[HERLEITUNG]` = eigene Rechnung, nicht
gemessen. `[UNGEPRUEFT]` = Annahme. `[UNGEMESSEN]` = Kostenwert, den es noch nicht gibt.

## par.1 WARUM

Nutzer 2026-11-21: v34/v35 gelten als Decke der heutigen Netzarchitektur; die Verbreiterung des
Value-Kopfs hat nichts gebracht. Gesucht ist eine qualitativ neue Architektur als Weg zu einem
grossen Elo-Sprung, etwa Attention ueber Spielobjekte statt eines festen Merkmalsvektors.
Vorgabe woertlich: *"sie soll die alte nicht überschreiben, sondern parallel verwendet werden
können."*

Daraus folgen zwei harte Randbedingungen, die dieser Prereg ihre Form geben:

1. **Additiv.** Alte Modelle (ONNX, pth, Encoder, `INPUT_SIZE`, `NUM_ACTIONS`) bleiben spielbar
   und trainierbar. Der neue Pfad ist ein eigener, waehlbarer Zweig daneben (par.4).
2. **Arena alt gegen neu muss moeglich sein.** Der Feature-Dispatch laeuft je Netz, nicht global
   (`engine/src/features.rs:1972-1976`, Doku zu `features_for_net`) `[GEPRUEFT]`; ein
   Entity-Netz gegen ein 2D-Netz im selben Lauf ist damit dieselbe Bauform wie heute 2D gegen
   flach.

**Was die Hypothese traegt, und was gegen sie spricht** (beides vor jeder Messung festgehalten):

* Fuer: die Beziehung "welche Quelle fuellt welche Reihe" steht nicht als Merkmal im Vektor, das
  Netz muss sie aus Zaehlungen lernen (`RESEARCH_evaluator_architecture_external_2026-09-25.md`
  Abschnitt 1, mit Pruefstellen `features.rs:804-879`) `[UEBERNOMMEN]`. Self-Attention zwischen
  Fabrik- und Reihen-Tokens waere genau die Struktur, die diese Beziehung direkt ausdrueckt
  `[HERLEITUNG]`.
* Gegen: dieselbe Recherche (Abschnitt 3.1) berichtet aus Schach rund +30 Elo fuer Transformer-
  Bausteine gegen rund +97 Elo fuer erweiterte Eingabemerkmale bei gleicher Rechenklasse, und
  stuft relationale Encoder als belegt nur fuer grosse, variable Entitaetsmengen ein; unsere
  Auslage ist klein und fest `[UEBERNOMMEN]`. Der einzige bisher gefahrene Trunk-Umbau (2D) war
  im Arena-Gating ein Wash: 416:384, p=0,30, obwohl die Orakel-Metriken 6/6 fuer 2D standen
  (`PREREG_2d_encoder.md` Zeile 1) `[GEPRUEFT am Kopf]`. **Die Prereg rechnet deshalb ausdruecklich
  mit einem Nullbefund** und ist so gebaut, dass er billig erkennbar ist (par.5, Stufe 1 als
  Stopp-Tor).

## par.2 Bestand und Andockstellen (geprueft)

### par.2.1 Wie heute ein Netz geladen und ausgewaehlt wird

Die Auswahl der Architektur faellt **an der Eingabeform der ONNX-Datei**, nicht an einem Knopf
oder an der Spec-Datei `[GEPRUEFT]`:

| Stelle | Was sie tut |
|---|---|
| `engine/src/net.rs:120-129` | `enum InputLayout { Flat(n), Planes{c,h,w}, PlanesPlusFlat{c,h,w,flat} }` |
| `engine/src/net.rs:365-369` | `Net::load_auto`: liest die Inputs aus dem Modell (`detect_layout`) |
| `engine/src/net.rs:812-824` | `detect_single_outlet`: Rang 2 -> `Flat`, Rang 4 -> `Planes`, **jeder andere Rang ist ein harter Fehler** |
| `engine/src/net.rs:832-851` | `combine_layouts`: genau zwei Inputs nur in der Reihenfolge Planes, Flat -> `PlanesPlusFlat` |
| `engine/src/features.rs:1983-2021` | `features_for_net`/`features_for_layout`: baut je Layout den Eingabepuffer; unbekanntes Layout -> `panic!` (Zweig `other =>`) |
| `engine/src/net_ort.rs:254-283` | ORT-CUDA-Pfad: dasselbe Layout-Match, Eingabenamen `"state"` bzw. `"planes"`,`"state"` |
| `engine/src/lib.rs:659, 1180, 1242, ...` | alle Python-Einstiege laden ueber `Net::load_auto` |

Folge fuer den Bau `[HERLEITUNG]`: ein Modell mit einem Rang-3-Input (`[batch, T, D]`, Tokens)
wird von jedem heutigen Wheel **laut abgelehnt** (net.rs:820-822), nicht still falsch
gefuettert. Ein neuer Layout-Zweig ist damit von Natur aus additiv: die bestehenden Match-Arme
bleiben byte-gleich, neu kommen ein Rang-3-Arm, ein `combine_layouts`-Arm und je ein Arm in
`features_for_layout` und `net_ort.rs`.

**Spec-Datei.** `models/v35-b16_brierbest.spec.json` traegt nur Such- und Heuristik-Knoepfe
(Huelle, Profil, `heuristik_variante`, `r5_net_solver` u.a.), **kein** Architektur- oder
Encoder-Feld `[GEPRUEFT]`. Die Spec ist also NICHT die Weiche; sie bleibt es auch im Plan.

### par.2.2 Wo INPUT_SIZE und NUM_ACTIONS stehen

* Engine: `pub const INPUT_SIZE: usize = 888` (`engine/src/features.rs:18`),
  `pub(crate) const NUM_ACTIONS: usize = 414` (`engine/src/net_mcts.rs:66`),
  `NUM_PLANES_CHANNELS = 79` auf 6x6 (`features.rs:1673-1675`) `[GEPRUEFT]`.
* Python: `INPUT_SIZE = 888 + _SUPPLY_DEMAND_EXTRA` (`config.py:60`, E4-Knopf haengt 48 Werte an,
  `config.py:59`), `NUM_ACTIONS = 414` (`config.py:68`), `HIDDEN_SIZE = 512` (`config.py:104`)
  `[GEPRUEFT]`.
* Vertragsschutz des Flach-Vektors: Vertragshash `6ef829e564c58bd5` (Kommentar `config.py:53`),
  Fixture `engine/tests/fixtures/feature_contract_v1.txt` (gelesen in `features.rs:3843-3849`),
  Netz-Paritaets-Fixture `engine/tests/fixtures/net_parity_champion.txt` `[GEPRUEFT: Dateien
  vorhanden, Inhalt nicht gelesen]`.
* Die Policy-Breite wird beim Laden aus dem ONNX gelesen (`detect_policy_width`, net.rs:864-868;
  Feld `policy_width`, net.rs:250-264) `[GEPRUEFT]`. Ein neues Netz mit Policy-Breite 414 braucht
  dort nichts.

### par.2.3 Die Champion-Architektur (Vergleichsgroesse)

`models/manifest_train_v35-b16_20261009_041044.json`: `cli_args.encoder = 2d`,
`cli_args.value_head = wdl`, `cli_args.hidden = None` (also `HIDDEN_SIZE` 512),
`engine_config.input_size = 888`, `num_planes_channels = 79`, `laufzeit.samples = 2832807`
`[GEPRUEFT]`. Aus dem Checkpoint `alphazero_v35-b16_brierbest.pth` gelesen: `conv.0.weight`
(48, 79, 3, 3), `conv.3.weight` (48, 48, 3, 3), also 2 Conv-Lagen a 48 Kanaele; Koepfe
`policy_head`, `moon_order_head`, `value_head`, `points_head`, `ownership_head`,
`opp_points_head`; **2.875.769 Gleitkomma-Parameter** (Grundmenge: alle Gleitkomma-Tensoren des
`model_state` ohne BatchNorm-Laufstatistiken; Einheit: Skalare) `[GEPRUEFT]`.

Rechenaufwand je Vorwaertspass rund 4,2 Mio MAC (RESEARCH Abschnitt 1) `[UEBERNOMMEN, dort
HERLEITUNG]`.

### par.2.4 Python-Seite

* Modellklassen: `MosaicNet` (`engine/py/neural_net.py:1784`), `Mosaic2DNet` (`:2114`, Doku
  "ADDITIV: ersetzt MosaicNet nicht, ist ein separates, paralleles Modul") `[GEPRUEFT]`.
* Encoder-Erkennung aus dem Checkpoint: `encoder_from_state_dict` (`neural_net.py:1773-1781`)
  liefert `"2d"`, wenn `conv.0.weight` im State steht, **sonst `"flat"`** `[GEPRUEFT]`.
* `train.py`: Whitelist `encoder not in ("flat", "2d")` (`train.py:1349-1350`); Dispatch in den
  Schleifen als `if encoder == "2d": ... else: <flat>` (`train.py:490, 542, 847, 899, 933`);
  Warm-Start ueber Encoder-Grenzen verboten (`train.py:1382-1386`) `[GEPRUEFT]`.
* `export_onnx.py`: `_export_flat` (`:120`, `input_names=["state"]` `:199`), `_export_2d`
  (`:226`, `input_names=["planes", "state"]` `:286`), Auswahl ueber `encoder_from_state_dict`
  (`:323-324`); Ausgabereihenfolge `policy, value, moon, points, ownership` plus optionale,
  per NAME erkannte Koepfe (`:173-191`, `:263-275`) `[GEPRUEFT]`.
* Merkmale fuer das Training kommen wahlweise aus Rust (`MOSAIC_FEATURES_FROM_RUST`, Weiche
  `state_to_planes`, `neural_net.py:850-858`; Rust-Pfad `state_to_planes_rust` `:171-180`);
  Paritaet Python gegen Rust fuer die Planes: `engine/examples/planes_parity.rs` `[GEPRUEFT:
  Datei vorhanden]`.
* Cache-Schluessel tragen `encoder` (`tools/build_cache_incremental.py:400`,
  `tools/build_cache_parallel.py:328`, `tools/build_cache_serial.py:64`) `[GEPRUEFT]`.

**Zwei Stolperstellen fuer den Bau** `[HERLEITUNG aus den Zeilen oben]`:

1. `encoder_from_state_dict` faellt fuer jeden Checkpoint ohne `conv.0.weight` auf `"flat"`.
   Ein Entity-Checkpoint wuerde STILL als flach erkannt, solange die Funktion nicht vorher auf
   einen eigenen Schluessel prueft.
2. Die `else`-Zweige in `train.py` behandeln alles, was nicht `"2d"` ist, als flach. Ein dritter
   Encoder-Wert muss dort ausdruecklich verzweigt werden, sonst trainiert er still den
   Flach-Pfad.

### par.2.5 Was zu Architektur und Kapazitaet schon entschieden ist (nicht als offen ausgeben)

| Befund | Quelle |
|---|---|
| 2D-Encoder from scratch gegen flach: Orakel 6/6 fuer 2D, Arena 416:384 Wash; seitdem trotzdem Champion-Encoder | `PREREG_2d_encoder.md` Zeile 1 `[GEPRUEFT am Kopf]` |
| Value-Kopf-Verbreiterung UND Rumpf-Widmung ausgeschlossen (0,272 und 0,19 gegen Baseline 0,27-0,34) | `PREREG_capacity_sim_frontier.md` par.4 `[UEBERNOMMEN]`; bestaetigt in `PREREG_special_tile_yield.md` Z. 941-942 |
| Netzgroesse-gegen-Sims-Frontier (Breiten-Arm) vom Nutzer geparkt: "das Problem sitzt im Value-Kopf" | `PREREG_capacity_sim_frontier.md` Zeile 1 `[GEPRUEFT am Kopf]` |
| Eingefrorener Trunk mit nur trainiertem Kopf: negativ, Decke real | `PREREG_frozen_trunk_head.md` Zeile 1 `[GEPRUEFT am Kopf]` |
| Value-Auslese-Diagnose zurueckgezogen, alle Zweige schon gefahren | `PREREG_value_readout.md` Zeile 1 `[GEPRUEFT am Kopf]` |
| Bewerter-Vortests E1-E4: E1 (Einpass-Konsum) an, 39,4 % billiger; E3 tot; E2/E4 tragen als Arme nicht | `PREREG_evaluator_pretests.md` Zeile 1 `[GEPRUEFT am Kopf]` |
| Attention/Transformer: im Bestand nur die ungebaute faktorierte Policy-/Action-Attention | `EXTERNAL_REVIEW_2026-08-08.md:361` `[GEPRUEFT]`; Abgleich RESEARCH Abschnitt 3.3 |
| Kosten eines Attention-Trunks (2 Schichten, Breite 64, 24 Tokens): rund +2,5 Mio MAC, +60 % | RESEARCH Abschnitt 3.2 `[UEBERNOMMEN, dort HERLEITUNG]` |

**Neu an dieser Prereg** ist also weder "mehr Kapazitaet" (geschlossen) noch "eine zweite
Sicht neben dem Flachvektor" (2D, Wash), sondern ein Trunk, dessen Grundoperation die Beziehung
zwischen Objekten ist. Ob das einen anderen Ausgang hat als 2D, ist genau die offene Frage.

## par.3 Architekturvorschlag (PLAN, nichts gebaut)

### par.3.1 Tokens

Objektzaehlung aus `docs/engine_manual.md:35-50, 185-189` `[GEPRUEFT]`: 4 kleine Fabriken und
1 grosse; je Spieler 6 Musterreihen, 1 Strafleiste (4 Plaetze), eine Kuppel aus 3x3 Slots fuer
Kuppelplatten zu je 2x2 Zellen; 3 offen ausliegende Kuppelplatten; 3 von 8 Wertungsplatten im
Spiel; Bonuschips auf den kleinen Fabriken.

Token-Satz (Vorschlag, Zahl `[HERLEITUNG]`):

| Typ | Anzahl | Inhalt (Beispiel) |
|---|---|---|
| Fabrik | 5 | Farbzaehlung Sonnenseite, Chip-Bits, Typ klein/gross |
| Musterreihe | 2 x 6 | Kapazitaet, Fuellgrad, Farbe, Besitzer (ich/Gegner) |
| Strafleiste | 2 x 1 | Belegung, Farben |
| Kuppelslot | 2 x 9 | belegt/frei, Plattenfarben je Zelle, Spezial-/Wildfeld, Zellbelegung |
| Auslage-Kuppelplatte | 3 | Farbzellen, Spezial/Wild |
| Wertungsplatte | 3 | Plattentyp (One-hot ueber 8) |
| Global | 1 | Runde, Phase, Beutel/Turm, Kuppelstapel-Wissen |

Zusammen 44 Tokens `[HERLEITUNG]`. Eine feinere Variante mit 36 Zell-Tokens je Kuppel statt 9
Slot-Tokens kaeme auf 98 Tokens; sie ist teurer (Attention quadratisch in T) und nur Stufe-1-Arm,
wenn die Slot-Variante nicht stoppt (par.6.2).

**Informationsmengen.** Kein Token darf mehr tragen als der ziehende Spieler rechtmaessig weiss.
Fuer den Kuppelstapel heisst das: nur, was `dome_pool_view` heute dem Flachvektor liefert
(`config.py` Kommentar zur +11-Erweiterung, Z. 61-63) `[GEPRUEFT am Kommentar]`. Jede neue
Mischstelle oder Kuerzung kaeme nach CLAUDE.md in `docs/architecture_reference.md`, Abschnitt
"Wo der Code Information ABSICHTLICH vernichtet" (`:103`) `[GEPRUEFT: Abschnitt vorhanden]`.

### par.3.2 Einbettung und Trunk

* Je Token-Typ eine eigene lineare Einbettung auf Breite d (Vorschlag d = 64), plus eine
  gelernte Typ-Einbettung; die Tokens bekommen ein festes Feature-Format [T, D_max] mit
  Null-Auffuellung, damit der ONNX-Input statisch bleibt (Rang 3 `[batch, T, D_max]`).
* 2 bis 3 Transformer-Encoder-Schichten (Pre-LN, 2-4 Koepfe, FFN 2d bis 4d).
* **Der 888er-Flachvektor bleibt zweiter Input** (Muster `PlanesPlusFlat`), also
  `TokensPlusFlat`: ONNX-Inputs `"tokens"` `[batch,T,D]` und `"state"` `[batch,888]`. Begruendung:
  die Recherche belegt abgeleitete Merkmale als staerker als einen Architekturwechsel
  (par.1); ein Entity-Netz ohne diese Merkmale wuerde zwei Fragen zugleich stellen. Fusion wie in
  `Mosaic2DNet`: gepoolte Token-Ausgabe (Mittel plus Max, oder ein CLS-Token) konkateniert mit
  dem Flach-Zweig, dann Linear auf 512.
* **Fabrik-Permutation.** Das Regelwerk kennt keine Positionsregel zwischen den kleinen
  Fabriken (RESEARCH Abschnitt 3.3, mit Pruefstelle `engine_manual.md:35-36, 97-110`)
  `[UEBERNOMMEN]`. Attention ohne Positionskodierung innerhalb des Typs "kleine Fabrik" waere
  damit per Konstruktion permutationsinvariant `[HERLEITUNG]`. Die Policy-Indizes sind aber an
  Fabrik-Positionen gebunden; das ist eine offene Frage (par.8).

### par.3.3 Koepfe: dieselben wie heute

Die Koepfe uebernimmt der Plan unveraendert in Bauform und Ausgabereihenfolge von
`Mosaic2DNet`: `policy` (414), `value` (WDL), `moon`, `points`, `ownership`, dazu je nach
Rezept `points_dist`, `value_wdl_logits`, `opp_points`, `endgame_margin`, alle per NAME vom
Lader erkannt (`export_onnx.py:173-191`; net.rs `opp_head_index`/`own_head_index`)
`[GEPRUEFT]`. Kein neuer Kopf (Nutzer-Regel "keine neuen Koepfe", RESEARCH Randbedingungen)
`[UEBERNOMMEN]`. Damit bleibt die Suche (`net_mcts.rs`) unberuehrt: sie sieht dieselben
Ausgaenge wie heute.

### par.3.3a Nachtrag 2026-11-22: welche Koepfe Tessa wirklich nutzt, und ein Vereinfachungsarm

Nutzer 2026-11-22: *"dann koennen wir evtl. den value head und manche hilfskoepfe vereinfachen.
bzw. anders aufbauen"*.

**Bestand (geprueft am Trainings-Manifest `models/manifest_train_v35-b16_20261009_041044.json`,
an Tessas Spec und am Code):**

| Kopf | Training | im Spiel gelesen? |
| --- | --- | --- |
| policy (414) | ja | ja, Prior der Suche |
| value (WDL) | ja | ja, Blattwert und Tiling-Stichentscheid |
| points | ja (`POINTS_WEIGHT` 0,5) | praktisch nein: `points_utility_w` = 0, der Blattwert-Blend steigt bei w = 0 aus (`net_mcts.rs:3551`) |
| opp_points | ja (`--opp-points-head`) | praktisch nein: `aggr_lambda` = 0, `score_utility_c` = 0 ("nur wirksam bei != 0", `net_mcts.rs:1048`) |
| ownership (2D) | Gewicht 0 (`ownership_weight` 0,0) | nein: Shaping und Tiling-Term auf 0 (laut Kommentar und Default, nicht bis zum letzten Aufrufer verfolgt) |
| moon | Gewicht 0 (`moon_loss_weight` 0,0) | kein Verbraucher gefunden (`moon_order_search_scale` 0) |
| endgame, conjunction, points_dist, ranking | aus | nein |

Folge: im Spiel entscheiden Policy und Value. Points und opp_points wirken hoechstens als
Hilfssignal im Training; ownership und moon sind Ballast (mitgeschleppt, untrainiert). Ob die
Hilfskoepfe den Trunk verbessern, ist nicht belegt (laut Memory "Hybrid head attribution": bei
400 Sims traegt der Value-Kopf; hier nicht nachgelesen).

**Vorschlag fuer die neue Linie:**

1. ownership und moon entfallen. Der Lader erkennt Koepfe am Namen (par.3.3); dass ein Netz
   ohne diese beiden laedt, ist `[UNGEPRUEFT]` und gehoert in die Stufe-0-Abnahme.
2. value bleibt WDL (Brier-Auswahl und Kalibrierung haengen daran).
3. points und opp_points werden EIN Hilfskopf (Endpunkte beider Spieler bzw. Endmarge), kleines
   Gewicht, reines Trainingssignal.
4. Mit Zell-Tokens werden Hilfskoepfe zu Auslesern je Token statt flacher Schichten auf dem
   gepoolten Zustand (Option fuer Seitenarm T, par.5b).

**Einordnung:** Stufe 1 behaelt fuer BEIDE Arme dieselben Koepfe wie heute, sonst fragt sie
Architektur und Koepfe zugleich. Die Vereinfachung ist ein eigener **Arm K nach Stufe 1**: dasselbe
Entity-Netz mit verschlankten Koepfen gegen das mit den alten, gleicher Korpus, mehrere Seeds,
Leseregel wie par.6.2 (Offline-Metriken als Stopp-Tor, Staerke nur in der Arena). "Keine neuen
Koepfe" bleibt gewahrt: Punkt 3 legt zwei bestehende zusammen.

### par.3.4 Groessenabgleich

Das Entity-Netz wuerde auf **2,88 Mio Parameter +/- 10 %** dimensioniert (Grundmenge und
Einheit wie par.2.3), damit Stufe 1 Architektur gegen Architektur vergleicht und nicht Groesse
gegen Groesse. MAC je Vorwaertspass wird im Bau-Artefakt mitberichtet; ein Netz mit gleichen
Parametern, aber deutlich hoeheren MAC wird in par.7 bepreist, nicht verschwiegen.

## par.4 Parallelitaets-Vertrag

### par.4.1 Was unveraendert bleiben MUSS

1. `InputLayout::Flat` und `InputLayout::PlanesPlusFlat`: Match-Arme in `net.rs`,
   `features.rs`, `net_ort.rs` byte-gleich.
2. `features::INPUT_SIZE` (888), `NUM_PLANES_CHANNELS` (79), `NUM_ACTIONS` (414) in Engine und
   `config.py`; der Vertragshash `6ef829e564c58bd5` und `feature_contract_v1.txt`.
3. `state_to_features_direct`, `state_to_planes_direct`, `state_to_features_2d_direct`: kein
   Wert aendert sich. Der Token-Bauer ist eine NEUE Funktion daneben, die diese nicht aufruft und
   nicht veraendert.
4. `MosaicNet`, `Mosaic2DNet`, `_export_flat`, `_export_2d`, `encoder_from_state_dict` fuer
   bestehende Checkpoints (Ergebnis fuer jeden vorhandenen `.pth` unveraendert).
5. Die Suche (`net_mcts.rs`) und jede Spec-Datei.

### par.4.2 Wie ausgewaehlt wird

Wie beim 2D-Encoder **am Modell selbst** (par.2.1): Engine ueber die ONNX-Eingabeform
(Rang 3 + Rang 2 -> neuer Layout-Zweig `TokensPlusFlat`), Python ueber einen eigenen
Checkpoint-Schluessel (Vorschlag Praefix `entity.`), der in `encoder_from_state_dict` VOR der
`conv.0.weight`-Pruefung abgefragt wird, und ueber `--encoder entity` in `train.py`. Kein
globaler Knopf, kein Env-Schalter: zwei Netze verschiedener Architektur muessen im selben
Prozess nebeneinander laufen koennen (Arena).

### par.4.3 Paritaets- und Regressionstests fuer den Altpfad (Stufe 0, Pflicht vor jedem Training)

* Netz-Paritaet des Champions gegen `engine/tests/fixtures/net_parity_champion.txt` gruen,
  frischer Prozess.
* Feature-Vertrag (`feature_contract_v1.txt`) gruen; Planes-Paritaet (`planes_parity.rs`) gruen.
* `cargo test --release --no-run` und `cargo test --release` gruen, inklusive
  `engine/examples/` und `engine/benches/` (CLAUDE.md, Abschnitt pre-push-Hook).
* `export_onnx.py` auf `v35-b16_brierbest.pth`: erzeugt ein ONNX, das Wert fuer Wert mit dem
  vorhandenen `alphazero_v35-b16_brierbest.onnx` uebereinstimmt (Ausgaben auf festen Zustaenden).
* `encoder_from_state_dict` liefert fuer alle vorhandenen `.pth` in `models/` dasselbe wie vorher.
* Neue Unit-Tests: `combine_layouts` mit [Tokens, Flat] -> neuer Arm, [Flat, Tokens] -> harter
  Fehler (Muster `net.rs:1176-1210`); Token-Bauer Python gegen Rust Wert fuer Wert (Muster
  `planes_parity.rs`).

### par.4.4 Anker-Invarianz

Der Bau aendert Engine-Code und erzwingt einen Wheel-Neubau. Nach CLAUDE.md, Abschnitt
"Nach jeder Engine-Aenderung: Anker-Invarianz pruefen", wuerde danach der eingefrorene Anker
`models/frozen_heuristics/hv4_anchor` Zug fuer Zug gegen das Artefakt-Wheel verglichen
(`/mosaic-anchor-invariance`). ROT heisst Nutzer-Entscheid, nicht Reparatur. Erwartung GRUEN,
weil der Anker eine Heuristik ist und kein Netz laedt `[UNGEPRUEFT]`.

## par.5 Stufenplan

**Stufe 0: Bau und Altpfad-Paritaet.** Token-Bauer (Rust plus Python-Zwilling), neuer
Layout-Zweig, `MosaicEntityNet`, Export-Zweig, Trainings-Dispatch. Davor ein **Lade-Smoke-Test**:
ein untrainiertes Entity-Netz exportieren und mit tract (`Net::load_auto`) sowie ORT laden und
auswerten. Ob tract alle noetigen Operatoren (batched MatMul, Softmax, LayerNorm) im
verwendeten Opset unterstuetzt, ist `[UNGEPRUEFT]`; scheitert es, ist das ein Stopp vor jedem
Training (par.8). Abnahme: alle Punkte aus par.4.3 und par.4.4 gruen, dazu die Inferenz-
Latenzmessung aus par.7.

**Gebaut als (2026-11-22, vor jedem Training): `fs_entity` = Zell-Tokens aus den Planes.**
Abweichend von der Token-Liste in par.3.1 (44 Objekt-Tokens) bildet `MosaicEntityNet`
(`engine/py/neural_net.py`, Commit 59f6e49f) die Tokens INNERHALB des Netzes aus dem
bestehenden Eingang `planes [79, 6, 6]`: jede der 36 Zellen wird ein Token mit ihren 79
Merkmalen (je Zelle eigenes und gegnerisches Brett, Geometrie-Masken roh und nach
Wertungsplatte, Erreichbarkeit, Spezialfeld; Kanal-Liste `engine/src/features.rs:1654-1668`),
lineare Einbettung plus gelernte Positions-Einbettung, Pre-LN-Bloecke mit Attention aus
Grundoperationen, LayerNorm; danach Flach-Zweig (888), Fusion und Koepfe UNVERAENDERT von
`Mosaic2DNet` geerbt. Fabriken, Musterreihen, Auslage und Wertungsplatten bleiben im 888er-Vektor
wie beim 2D-Netz.

Gruende: (1) gleiche Eingaenge wie Tessas Netz, darum laedt `net.rs` das Netz ueber das bestehende
Layout `PlanesPlusFlat` ohne Engine-Aenderung (Rust gegen PyTorch auf 20 Zustaenden aus
frozen_v3: hoechstens 1,4e-7, mit tract 0.21); Datensatz, Cache und Rust-Merkmale bleiben
unveraendert, und der Altpfad (par.4.3) ist per Konstruktion unberuehrt. (2) Es ist genau die
Zell-Darstellung, die Seitenarm T verlangt (par.5b). (3) Stufe 1 vergleicht damit "Attention ueber
Zellen gegen Conv ueber Zellen" auf identischen Eingaben, also die Trunk-Frage ohne
Merkmals-Konfundierung. Was diese Bauform NICHT prueft: Objekt-Tokens fuer Fabriken und
Musterreihen (die faktorierte Policy aus par.8 Frage 2 haette sonst keine Fabrik-Tokens). Das
bleibt ein spaeterer Arm.

Groessenabgleich (par.3.4): d_model 48, 2 Bloecke, 4 Koepfe = 2.864.201 Parameter gegen
2.875.769 bei Tessa (Faktor 0,996; gezaehlt an `alphazero_v35-b16_brierbest.pth`). Kosten je
Aufruf: die Messung in par.7a/7b war fuer T = 44 und d = 64; fuer T = 36 und d = 48 ist sie
`[UNGEMESSEN]` und gehoert in Stufe 0. Festgehalten in `tools/tests/test_entity_net.py`.

**Rezept:** `models/entity_stage1.recipe.json`, Klassen `fs_2d` und `fs_entity`. Tessas
Trainingsrezept (Manifest `models/manifest_train_v35-b16_20261009_041044.json`, cli_args und
mosaic_env) ohne `--load`; kalter Start mit genau diesem Rezept hat einen Praezedenzfall
(`v30-b01`, lr 5e-5, cosine, 12 Epochen). Die "40 Epochen" aus par.7 sind damit ueberholt: es
sind 12 wie beim Praezedenzfall; ob 12 fuer einen kalten Attention-Trunk reichen, zeigt die
Lernkurve des Kostentors. Monolith: `data/.cache_58500785fe54.h5`, zusammengefuegt 2026-11-22
aus neu gebauten Datei-Bloecken (1.600 Bloecke, `tools/build_cache_incremental.py`) ueber den
TRAININGSANTEIL des Fensters (1.480 Dateien, `tools/window_train_split.py`, Liste
`data/window_v35_b09_train.txt`). Sein Schluessel ist derselbe wie im Cache von Tessas Training
(`58500785fe54`). Ein erster Monolith ueber alle 1.600 Dateien
(`data/.cache_window_v35_b09_rebuild.h5`, Schluessel `d3c8ddf18950`) wurde von train.py zu Recht
abgelehnt (Obermenge des Trainingsanteils).

**Stufe 1: Offline-Training, Architektur gegen Architektur.** Zwei Arme, beide **from
scratch** (Praezedenz `PREREG_2d_encoder.md`: Warm-Start konfundiert die Architekturfrage),
identischer Korpus, identisches Rezept bis auf `--encoder` und `--seed`:

| Arm | Netz |
|---|---|
| `fs_2d` | `Mosaic2DNet`, Champion-Bauform (par.2.3) |
| `fs_entity` | `MosaicEntityNet`, groessenabgeglichen (par.3.4) |

Korpus: das Trainingsfenster des Champions laut seinem Manifest (2.832.807 Samples, par.2.3),
oder, falls nicht mehr vollstaendig vorhanden, ein festgeschriebenes Teilfenster; beides
`[GEPRUEFT 2026-11-22: vollstaendig, 1.600 Dateien, siehe par.8 Frage 3]`. Das Fenster wird vor dem ersten Lauf als Dateiliste ins Lauf-Manifest geschrieben
und gegen beide Arme gediffed.

**Stufe 2: Arena.** Nur wenn Stufe 1 nicht stoppt (par.6.2). Bester `fs_entity` gegen besten
`fs_2d`, gleiche Spec (`v35-b16_brierbest.spec.json`), gleiche Sims (400). Erst bei einem GO
dort kaeme ein Warm-Start-Pfad (Entity-Netz auf dem Champion-Korpus nachtrainiert) gegen Tessa
in Frage; das waere eine eigene Prereg.

## par.5b Seitenarm T: Tiling enger an das Netz koppeln (registriert 2026-11-22, PLAN, nichts gebaut)

**Nutzer 2026-11-22:** *"vielleicht ist ein dfs solver gar nicht das richtige fuer das tiling. das
haengt dann nicht sauber mit dem netz zusammen. koennen wir als seiten arm in die neue
architektur mitaufnehmen"*.

**Bestand (geprueft 2026-11-22):** das Tiling entscheidet heute ein exakter DFS-Loeser
(`engine/src/tiling_solver.rs:1`, "Exakter Brute-Force-Solver (DFS) fuer die Tiling-Phase"), der
den Rundenscore maximiert, mit Huellen-Bewertung und Netz-Stichentscheid
(`best_first_step_exact_or_valued_envelope`, `tiling_solver.rs:1880`). Die Suche legt im Drafting
keinen Stein; das Tiling erreicht sie nur ueber die Netzeingabe (Variante C, INPUT_SIZE 884)
und die Huelle (`docs/architecture_reference.md`, Leitsatz-Absatz). Das Netz bewertet also nie
das Brett NACH dem Tiling, das der Loeser waehlt; es sieht nur, was der Loeser fuer moeglich
haelt.

**Vorgeschichte, alle in `PREREG_round_transition_search_sampling.md` (geprueft an den
Ueberschriften und Tabellen):**

- Netz-Stichentscheid im Loeser: TRAEGT, Block-z +3,43, 224:176 (par.16.12). Er ist mehr als ein
  Gleichstands-Brecher: `select_best_tiling_candidate` waehlt unter bis zu 12 Kandidaten nach
  Punkte mal Siegchance, kann also einen Punkt kippen, aktiv in den Runden 2-4 (par.16.1 dort,
  mit Zeilenangaben in `tiling_solver.rs`; Stand 2026-09-17, hier nicht erneut nachgelesen).
- Netz ueberstimmt die exakte Reihenfolge: SCHADET in Runde 4, Runde 3 ohne Verdikt (par.16.9).
- Rundenscore frei mit dem Value gemischt (`envelope_tiling_value_w`): Nullbefund
  (`PREREG_geometric_envelope.md` par.8.6a/8.6c, laut par.14.2 dort, nicht selbst nachgelesen).
- Top-K-Tiling (Loeser liefert eine kleine Menge fast gleichwertiger Endbretter, das Netz waehlt
  darunter nach dem Wert NACH Tiling und Neubefuellung): registriert, nie gebaut, weil an ein
  positives Variante-B-Ergebnis gekoppelt (par.14, par.16.10).

Die Linie ist also: das Netz hilft dort, wo der Loeser indifferent ist, und schadet, wo es ihn
ueberstimmt. Der Nutzer-Einwand zielt auf den Raum dazwischen: Endbretter mit KNAPP
verschiedenem Rundenscore, aber verschiedenem Zukunftswert.

**Warum in diese Prereg:** ein Netz mit Objekt-Tokens (Reihen, Zellen, Platten als eigene
Tokens, par.3.1) koennte genau diese Endbretter feiner unterscheiden als der 2D-Trunk. Der Arm
ist von der Architektur aber nicht abhaengig; er laeuft mit jedem Netz, das einen Wert fuer das
Brett nach dem Tiling liefert.

**Varianten, von klein nach gross:**

- **T1, Top-K mit Schranke** (Bauform par.14 dort): der Loeser liefert alle Endbretter mit
  Rundenscore >= Optimum - delta (delta in Punkten, vor dem Lauf fest), das Netz bewertet jedes
  Brett nach dem Tiling (mit Variante B: nach einer gezogenen Neubefuellung) und waehlt das
  beste. Kein neuer Kopf, kein neuer Aktionsraum.
- **T2, Netz-Tiling ohne Schranke:** Suche ueber die Tiling-Aktionen mit Netzbewertung, Loeser nur
  noch als Kandidatengenerator. Nach par.16.9 dort mit Vorsicht: genau das Ueberstimmen hat
  geschadet.

**Was der heutige Stichentscheid bewertet (am Code geprueft 2026-11-22):**

- **Kandidaten:** `top_k_tilings(state, pi, 12)` (`tiling_solver.rs:1703`, `NET_TILING_TOPK = 12`
  `:1191`): bis zu 12 vollstaendige Tiling-Abschluesse DES SPIELERS AM ZUG, aus dem DFS, nach
  Brett-Signatur dedupliziert (`:1079`).
- **Bewerteter Zustand:** `TilingOutcome::final_state` = das Brett, wenn dieser Spieler keinen
  Tiling-Schritt mehr hat (`:962-966`, Blatt in `collect_tilings`: `final_state: state.clone()`
  bei leerer Schrittliste). Das ist ein Zustand MITTEN in der Tiling-Phase: das Tiling des
  Gegners ist nicht ausgefuehrt, die Rundenabrechnung nicht gelaufen, keine Neubefuellung
  gezogen.
- **Bewertung:** `net_tiling_tiebreak_value` (`self_play.rs:2489`): ein Netzaufruf auf diesem
  Zustand, Value-Kopf als `(v+1)/2` aus Sicht des Spielers am Zug; der Punkte-Kopf nur mit
  `MOSAIC_TILING_PUNKTE_W` != 0 (Default 0).
- **Auswahl:** `select_best_tiling_candidate` (`tiling_solver.rs:1272`), Default-Modus 0:
  `Rundenpunkte x P(Sieg)`; Modus 1 (`MOSAIC_TILING_SELECT=1`) waere reines `P(Sieg)`. Der
  Doc-Kommentar dort nennt selbst das Risiko, dass das Produkt die Punkte doppelt zaehlt
  (einmal im Netzwert, einmal als Faktor). Modus 1 ist gemessen und verworfen:
  `PREREG_t37_tiling_criterion.md`, 284 gegen 292, p = 0,33, H0, Bestand bestaetigt (laut
  `archive/history.md:10353`; Stand 2026-08-08, aelteres Netz, Prereg-Koerper nicht nachgelesen).
- **Wann:** nur Runden 2-4 (`net_tiling_tiebreak_applies`, `:1184`). Runde 1 entscheidet die reine
  Punktemaximierung, Runde 5 die exakte Endwertung (`best_first_step_exact`, Zweig 3).
- **Reihenfolge der Zweige** in `best_first_step_exact_or_valued_envelope` (`:1880-1950`):
  Spaltenbau- und Vorzugs-Routing, Plattenterm, Huellen-Zweig, erst dann der Stichentscheid.
  Fuer Tessa stehen `envelope_tiling_w` und `envelope_tiling_value_w` auf 0 (Spec); dass der
  Huellen-Zweig damit tatsaechlich aus ist (`envelope.is_off()`), ist aus den Spec-Werten
  geschlossen, nicht am Aufrufer nachverfolgt.

**Folge fuer T1:** T1 ist NICHT der Bestand unter neuem Namen. Es unterscheidet sich in vier
Punkten, die einzeln messbar sind:

1. bewerteter Zustand NACH Gegner-Tiling, Rundenabrechnung und (Variante B) einer Neubefuellung,
   statt mitten im Tiling;
2. Auswahl nach reinem Wert unter einer Punkte-Schranke (Optimum - delta), statt Produkt
   Punkte x P(Sieg) ueber die Top-12;
3. auch in Runde 1;
4. optional mit Mittel ueber mehrere Neubefuellungen. Nach dem Befund in
   `PREREG_deep_search_disagreement_precheck.md` par.8 (eine einzelne gezogene Welt ist
   instabil) waere das eher Pflicht als Option; ungemessen.

Punkt 2 ist teilweise schon beantwortet: reines P(Sieg) statt des Produkts war flach (t37). Neu
an T1 bleibt vor allem Punkt 1, der Zeitpunkt der Bewertung.

**Der tiefere Befund: das Tiling wird nie gelernt (am Code geprueft 2026-11-22).** Nutzer
2026-11-22: *"in den runden 1-3 bereit ich mir alles vor um in den runden 4-5 die meisten punkte
zu holen. dementsprechend bau ich das tiling nicht immer auf das kurzfristige punktmaximum aus"*.

- Tiling-Records tragen Policy-Gewicht 0; sie sind One-Hot-Zuege des Loesers, "Tiling macht der
  DFS-Solver" (`engine/py/corpus_dataset.py:1955-1959`).
- Runde 1 waehlt nach reinen Rundenpunkten (`tiling_solver.rs:1184`, Netz erst ab Runde 2); in den
  Runden 2-4 sieht das Netz nur die 12 punktbesten Abschluesse (Sortierung nach Punkten laut
  Doku-Kommentar `tiling_solver.rs:970`, nicht im Code nachverfolgt).

Folge (Herleitung): Self-Play spielt in jeder Partie auf BEIDEN Seiten kurzfristig maximierte
Tilings. Eine Investition in Runde 1-3 fuer Runde 4-5 kommt im Korpus praktisch nicht vor, der
Value-Kopf kann ihren Wert nie gelernt haben, und die Arena kuerzt den Defekt weg (symmetrischer
Defekt, CLAUDE.md "Symmetrische Defekte sieht keine Arena"). Erkundung (Temperatur, Ausfluege)
wirkt nur im Drafting. Das passt zu par.16.9 dort (Netz-Ueberstimmung in Runde 4 schadete): ein
Value-Kopf ohne Investitions-Bretter im Training kann sie nicht verlaesslich bewerten. Ein
Value-gestuetzter Waehler (T1) allein wuerde darum ausserhalb seiner Trainingsverteilung
bewerten.

**Rahmen (Nutzer 2026-11-22):** *"ich wuerd das im prereg fuer die neue architektur
beruecksichtigen. tessa bleibt in der form wie sie ist."* Seitenarm T gehoert damit zur
Linie der neuen Architektur; Tessa (Modell, Spec, Tiling-Pfad) wird nicht veraendert, auch nicht
ueber einen Knopf in ihrer Spec.

**Stufen von T:**

- **T-V, Vorpruefung im vorhandenen Korpus (billig, kein Training):** wie oft verbaut der
  Loeser-Zug in Runde 1-3 Moeglichkeiten fuer Runde 4-5? Kandidaten-Masse, je vor dem Bau am
  Code und an `docs/engine_manual.md` festzulegen: (a) Anteil der Tiling-Entscheide, bei denen ein
  Kandidat unterhalb des Punktemaximums eine Spalte, ein Spezialfeld oder ein Plattenkriterium
  offenhaelt, das der gewaehlte Zug schliesst; (b) Punkteabstand dieser Kandidaten zum Maximum.
  Ist (a) selten, endet T ohne Bau.
  **Instrument (geprueft 2026-11-22):** `tools/probes/counterfactual_tiling_ranking.py` (par.16
  dort) taugt dafuer NICHT: seine Wahrheitsquelle ist eine Suche mit Netzwert nach dem
  Rundenuebergang, also genau der Value-Kopf, der Investitions-Tilings nie gesehen hat
  (Zirkelschluss). T-V braucht eine Wahrheitsquelle bis Spielende: je Kandidat mehrere
  Fortsetzungen derselben Partie bis zum Ende (gekoppelte Zufallsseeds, beide Seiten mit
  demselben Spieler), verglichen an Endpunkten und Ausgang. Das ist ein eigener Bau, noch nicht
  begonnen.
  **Bauplan T-V (eingetragen 2026-11-22, VOR dem Bau eines Laufs; Parameter mit "Vorschlag" sind
  vor dem ersten Lauf vom Nutzer zu bestaetigen):**
  - *Bausteine, geprueft 2026-11-22, ohne Engine-Aenderung:* Kandidaten aus
    `tiling_candidates_json` (`engine/src/lib.rs:2194`, ruft `top_k_tilings`, liefert je Kandidat
    `points`, `end_scoring` und den Zustand nach dem kompletten Tiling dieses Spielers);
    Fortsetzung bis Spielende ueber `net_self_play_games(..., seed_positions_path=...)`
    (`engine/src/lib.rs:469`, Start aus beliebigem Zustand `self_play.rs:9472`); die Records kommen
    als JSON zurueck, es entstehen keine Korpusdateien. Partie-Seed = Basis + i x Konstante
    (`self_play.rs:9466`): je Kandidat ein Aufruf mit derselben Basis koppelt Fortsetzung i ueber
    alle Kandidaten (gleiche Rekonstruktion des Verdeckten, soweit die Sammlungen gleich sind;
    Kandidaten mit anderem Abwurf in die Schachtel sind nur naeherungsweise gekoppelt).
  - *Grundmenge:* Tiling-Entscheide = (Partie, Runde 1-3, Spieler), jeweils der ERSTE
    Tiling-Record dieses Spielers in der Runde, aus dem Tessa-Korpus
    `data/selfplay_v35-b16-policy-s400_*` (4.000 Partien). Stichprobe per festem Seed.
  - *Kandidaten (Fassung 2026-11-22, ersetzt das Punktefenster delta):* Nutzer: *"zum schluss
    gewinnt derjenige mit den hoeheren punkte. die endwertung gehoert beruecksichtigt."* Ein
    Fenster nur ueber die Rundenpunkte haette genau die Investitionen abgeschnitten: laut
    Punkte-Anatomie (unten) holen Menschen in Runde 2-4 WENIGER Platzierungspunkte als die KI und
    gewinnen ueber die Endwertung (19,1 gegen 9,1 Punkte). Aus `k = 64` Kandidaten (nach Dedup; der
    Sammler haelt hoechstens 400 Blaetter, `tiling_solver.rs:912`) werden gewaehlt:
    - `ref` = der GESPIELTE Zug, erkannt an Kuppel-Belegung und Chip-Rest des Spielers im ersten
      Record der Folgerunde (vor jeder Chip-Aufnahme). Erste Fassung nahm das Punktmaximum; das war
      falsch: in 9 von 60 Entscheiden gab es mehr Chips aus als noetig, Tessa hatte in allen 9 die
      sparende Variante gespielt (am Korpus geprueft 2026-11-22). Gespielter Zug nicht unter den
      Kandidaten: Entscheid nicht verwertbar (Funktionstest: 2 von 138).
    - `total` = bestes Rundenpunkte + `end_scoring` (Endwertung des Bretts nach dem Tiling, wie sie
      jetzt stuende), falls besser als `ref`; `endgame` = bestes `end_scoring` allein, falls besser.
    - Drei Chip-Klassen (Nutzer: *"die kunst liegt wirklich in der frage wann verwend ich welche
      bonuschips fuer das maximieren der (end)punkte"*): `chips_colors` = gleiche Punkte,
      Endwertung und Chip-Zahl wie `ref`, aber andere Rest-Hand (WELCHE Chips);
      `chips_keep` = bestes Punkte + Endwertung mit mehr Chips uebrig (WIE VIELE);
      `chips_save` = bestes Punkte + Endwertung mit der groessten Rest-Hand (moeglichst nichts
      ausgeben).
    Ausgewertet wird je Klasse getrennt. Funktionstest (2026-11-22, 138 Entscheide aus 3
    Korpusdateien, n klein): 60 mit mindestens einer Alternative (Runde 1: 2 von 43, Runde 2: 33
    von 48, Runde 3: 25 von 47); Klassen `chips_keep` 33, `chips_colors` 30, `chips_save` 24,
    `endgame` 21, `total` 17. Gegen den gespielten Zug gibt es keine kostenlose Chip-Ersparnis
    mehr (0 von 60): Tessa spart Chips schon, wenn es nichts kostet; offen ist, ob sie spart, wenn
    es jetzt Punkte kostet. Mit bis zu 5 Alternativen ist die Bonferroni-Schwelle 0,01; bei
    `M = 8` ist das kleinste moegliche p 1/256, also erreichbar.
  - *Wahrheitsquelle:* je Kandidat `M` gekoppelte Fortsetzungen bis Spielende, beide Seiten Tessa
    (`models/alphazero_v35-b16_brierbest.onnx`, Spec `models/v35-b16_brierbest.spec.json`, 400
    Sims, ohne Wurzelrauschen). Masszahl je Fortsetzung: Endpunkt-Margin aus Sicht des Spielers,
    der getilt hat (Einheit Punkte), dazu Sieg/Niederlage. Kein Value-Kopf in der Wahrheit, darum
    kein Zirkelschluss.
  - *Test je Entscheid (Vorschlag):* gepaarte Differenz Alternative minus Referenz ueber die `M`
    Fortsetzungen, einseitig, exakter Vorzeichen-Permutationstest (kein Verteilungsmodell; bei
    `M = 8` kleinstes moegliches p 1/256), Bonferroni ueber die bewerteten Alternativen (alpha
    0,05 / Zahl der Alternativen). Ein Entscheid gilt als "Investition gefunden", wenn eine Alternative signifikant
    besser ist. Die Masszahl ist der Endstand-Margin bis Spielende, schliesst die
    Endwertung also ein.
  - *Leseregel (Vorschlag):* T-V POSITIV, wenn "Investition gefunden" in mindestens 10 Prozent der
    Entscheide mit Alternative auftritt UND der mittlere Margin-Gewinn dort mindestens 1 Punkt
    betraegt; sonst endet T ohne Bau. Berichtet je Klasse (`total`, `endgame`, `chips`). Unter H0 liegt die Fehlerrate je Entscheid durch die
    Bonferroni-Korrektur bei hoechstens 5 Prozent; 10 Prozent ist damit das Doppelte.
    Berichtet wird zusaetzlich je Runde, der Punkteabstand (Mass (b)) und die Siegquote.
  - *Umfang (Vorschlag):* Pilot mit 20 Entscheiden mit Alternative und `M = 8`, um die Kosten je
    Fortsetzung zu MESSEN; danach Hauptlauf mit `N` und `M` aus der gemessenen Kostentabelle.
    Grobe Herleitung, ungemessen: eine Fortsetzung ab Runde 1-3 ist kuerzer als eine Partie; die
    Arena brauchte 22,9 s Wanduhr je volle Partie bei 10 Threads.
  - *Werkzeug:* `tools/probes/tiling_investment_probe.py` (Phasen select, playout, report;
    wiederaufnehmbar ueber die Ergebnisdatei).
  - *Mass (a) der Kurzfassung oben* (offengehaltene Spalte, Spezialfeld, Plattenkriterium) wird
    NICHT als Entscheidungsmass gebaut: die Fortsetzung bis Spielende misst den Wert der offenen
    Optionen direkt; die strukturelle Beschreibung der gefundenen Investitionen folgt erst, wenn
    welche gefunden sind.
  **Punkte-Anatomie (gemessen 2026-11-22, `tools/probes/points_anatomy.py`, Artefakt
  `evaluations/artifacts/points_anatomy_20261122.json`, einthreadig parallel zur Arena auf
  Nutzer-Freigabe).** Quellen: 48 Partien Mensch gegen KI aus `static/log` (KI-Seite am Namen
  erkannt, verschiedene Modelle seit 2026-08), 300 Arena-Partien Stufe 2 (A = `fs_entity`,
  Seitenzuordnung gegen den Arena-Zwischenstand geprueft: 172:128), 1.000 Partien Tessa-Korpus.
  Korrektur 2026-11-23: die Seitenzuordnung der Arena-Logs las ein Feld `swapped`, das
  paired_gating nicht schreibt (richtig: `board0_name`); die Arena-Werte jenes Laufs mischten darum
  die Seiten in Orientierung 2. Die Tabelle unten traegt keine Arena-Werte; die korrigierten stehen
  in par.11.
  Einheit Punkte je Spieler und Partie, Mittel.

  | | Mensch | KI (Logs) |
  | --- | --- | --- |
  | Siegquote | 0,65 | 0,35 |
  | Endstand | 66,3 | 59,5 |
  | Platzierung Runde 1 / 2 / 3 / 4 / 5 | 4,1 / 7,8 / 9,5 / 11,6 / 16,6 | 2,9 / 10,2 / 12,4 / 14,9 / 14,9 |
  | Endwertung gesamt | 19,1 | 9,1 |
  | Vertikale Reihen (n = 29) | 12,3 | 4,1 |
  | Diagonale Reihen (n = 18) | 4,4 | 0,6 |
  | Eckplatten (n = 21) | 11,7 | 6,2 |
  | Spezialfelder (n = 8) | -5,6 | -10,9 |
  | Chip-Vervollstaendigungen (Faelle) | 66 | 71 |
  | davon mit 2 / 3 Chips | 34 / 18 | 23 / 38 |
  | Platzierungspunkte einer Chip-Reihe | 3,4 | 3,4 |

  Tessa-Korpus: Chip-Hand zu Beginn des Tilings ab Runde 2 rund 4, Einsatz je Runde rund 2 (so
  viel wie zufliesst; Untergrenze, aus der Abnahme zwischen Records). Arena und Self-Play loggen
  den Chip-Einsatz nicht (`self_play.rs:7501`, ohne `log_event`), die Arena-Spalte dafuer ist leer.
  Lesart: der menschliche Vorsprung entsteht in der Endwertung, nicht in den Rundenpunkten; beim
  Chip-Einsatz zahlt die KI oefter den teuren Weg (3 beliebige statt 2 passende). Kleine n je
  Platte, Gegner gemischt: Richtung, keine Effektgroesse.

- **T0, Tiling-Erkundung im Self-Play der neuen Linie:** in Runde 1-3 waehlt die Seite mit kleiner
  Wahrscheinlichkeit einen anderen Kandidaten aus einem breiteren Fenster unterhalb des
  Punktemaximums statt des Loeser-Zugs; die Partie laeuft normal weiter, der Value-Kopf lernt aus
  dem Ausgang. Das Tiling-Gegenstueck zu den Drafting-Ausfluegen. Erfordert eine eigene
  Self-Play-Erzeugung; mit welchem Generator (eingefroren Tessa als reiner Erzeuger mit
  Erkundungsknopf im Self-Play-Code, ohne Aenderung ihrer Spiel-Identitaet, oder das neue Netz),
  ist Nutzer-Entscheid vor dem Bau.
- **T1, Value-gestuetzte Tiling-Wahl,** erst auf einem Netz, das mit T0-Korpus trainiert ist; wie
  oben, Bewertung nach Gegner-Tiling und Rundenabrechnung, Mittel ueber Neubefuellungen.
- **T2** nur nach positivem T1, mit eigener Registrierung.

**Einordnung in den Stufenplan par.5:** Stufe 1 vergleicht die Architekturen auf DEMSELBEN
Bestandskorpus und bleibt davon unberuehrt; ein Entity-Netz aus Stufe 1 kennt also ebenfalls
keine Investitions-Tilings. T0 ist darum eine eigene, spaetere Stufe nach Stufe 2 (oder parallel
als Datenfrage, falls T-V positiv ist); die Reihenfolge entscheidet der Nutzer.

**Netzform fuer Seitenarm T (eingetragen 2026-11-22, PLAN):** Nutzer-Frage *"wie wuerde das netz
fuer den seitenarm t aussehen? mehr features? mehr inputs? generell andere form?"*. Kurzantwort:
der Engpass ist zuerst der Datensatz (T0), nicht die Form; je nach Stufe braucht es aber eine
bestimmte Darstellung und fuer T2 einen anderen Policy-Ausgang.

Bestand (geprueft 2026-11-22):

- Tiling-Zuege stehen schon im Aktionsraum: `tiling` = 274 + Musterreihe x 9 + Feld (IDs 274-327),
  `use_chips` 395-400, `end_tiling` 1 (`engine/src/features.rs:2142-2174`). Der Policy-Kopf kann
  sie ausgeben; er bekommt nur nie ein Lernsignal (Policy-Gewicht 0, oben).
- Die Netzeingabe traegt seit Variante C die Tiling-Projektion des Loesers (INPUT_SIZE 884), also
  die Sicht des kurzfristig besten Abschlusses. Fuer Investitionen ist das eher ein Anker in die
  falsche Richtung (Herleitung).
- Value-Kopf (Partieausgang) und Punkte-Kopf (Endpunkte) passen zur Frage "was bringt das in Runde
  4-5"; T braucht keinen neuen Kopf (Nutzer-Regel "keine neuen Koepfe").

| Stufe | wer entscheidet das Tiling | was das Netz braucht |
| --- | --- | --- |
| T0 | Loeser, mit Erkundung | nichts Neues am Netz, nur die Daten |
| T1 | Loeser liefert Kandidaten, Netz bewertet die Endbretter | dieselben Koepfe; eine Darstellung, die Endbretter fein unterscheidet |
| T2 | Netz waehlt die Tiling-Zuege selbst | faktorierter (zeigender) Policy-Ausgang ueber Paare Musterreihe x Zelle |

1. **Eingaben: eher anders zuschneiden als viele neue.** Ob ein Investitions-Brett gut ist,
   haengt an Groessen ueber Runde 4-5: noch vollendbare Spalten, erreichbare Spezialfelder,
   Reststeine je Farbe. Manches steht schon im Zustand (`cell_reachable_mask`, `col_f_max` je
   Spieler, Beutel und Turm); was davon im 888er-Vektor landet, ist NICHT nachgesehen. Vor jedem
   neuen Merkmal kommt der Abgleich mit dem Bestand (CLAUDE.md "erst pruefen, dann bauen").
2. **Darstellung: fuer T die Zell-Token-Variante.** Tiling ist eine Entscheidung je Zelle, Spalten
   und Spezialfelder sind Muster ueber Zellen; ein Netz mit je einem Token pro Zelle kann solche
   Beziehungen direkt abbilden (Herleitung). Fuer T1 und T2 ist die Zell-Variante (98 Tokens,
   par.3.1) darum Pflicht, nicht optionaler dritter Arm (par.8 Frage 6 entsprechend angepasst).
   Stufe 1 der Architektur bleibt davon unberuehrt.
3. **Ausgang: erst fuer T2 eine andere Form.** Heute ist die Policy ein fester 414er-Vektor auf
   einem gepoolten Zustand. Fuer Tiling-Zuege passt ein zeigender Ausgang: jeder Tiling-Zug ist ein
   Paar (Musterreihen-Token, Zell-Token), der Logit kommt aus beiden Token-Ausgaben. Die ID-Liste
   und damit die Ausgabeform bleiben gleich, nur die Herkunft der Logits aendert sich. Das ist
   par.8 Frage 2 (faktorierte Policy) und wuerde Drafting und Tiling zugleich bedienen; es lohnt
   sich erst, wenn T1 zeigt, dass der Value Investitionen richtig einschaetzt.

Reihenfolge: T0 ohne Netzaenderung; T1 mit Zell-Tokens; zeigender Ausgang erst fuer T2; neue
Eingaben nur nach dem Abgleich mit dem 888er-Vektor und gezielt fuer Information ueber Runde 4-5.

**Option fuer T: Hilfsziel je Zelle (eingetragen 2026-11-22).** Mit Zell-Tokens laege ein Ausleser je
Zelle nahe: "wird diese Zelle bis Spielende gefuellt bzw. bringt sie Punkte?" Das waere genau das
Langfristsignal, das Investitionen bewertbar macht. **Vorbehalt, ausdruecklich:** das ist der
alte Ownership-Gedanke in neuer Form, und der ist gemessen gescheitert: laut Memory trug der
Tiling-Verbraucher nicht ("Konsument-Arena negativ") und der Kopf sagte das Eintreten vorher,
nicht die Erreichbarkeit ("Kopf sagt Eintreten, nicht Erreichbarkeit"); die Belege stehen in den
`PREREG_ownership_*.md` und sind hier NICHT nachgelesen. Darum nur als Option, erst NACH T0:
ohne Investitions-Partien im Korpus lernt auch ein Kopf je Zelle nur das kurzfristige
Loeser-Verhalten. Vor einem Bau sind die Ownership-Preregs zu lesen und zu benennen, was diesmal
anders waere (Ziel, Darstellung, Korpus).

**Was schon gemessen ist (Stufe 0 von T):** die Mehrdeutigkeits- und Rangsonde aus par.14.3
dort ist als par.16 gelaufen. Mehrdeutig (mehr als ein rundenscore-naher Kandidat) waren 20 / 48
/ 71 / 73 von je 400 Stellungen in R1-R4 (par.16.8 dort), im R4-Volllauf 72,33 Prozent von
1.106 Stellungen mit mindestens zwei Kandidaten, andere Grundmenge (par.16.9 dort, Tabelle M1);
die Definitionen beider Zaehlungen sind hier nicht abgeglichen. Vor einem Bau von T1 ist zu
klaeren, was T1 ueber den heutigen Top-12-Stichentscheid hinaus taete: der wichtigste Unterschied
waere die Bewertung NACH dem Tiling statt der Siegchance davor. Das ist der erste Punkt, den ein
Bau-Auftrag am Code nachweisen muss.

## par.6 Leseregeln (vor jeder Messung festgelegt)

### par.6.1 Stufe 0

Binaer: jeder Punkt aus par.4.3 gruen, Anker GRUEN oder Nutzer-Entscheid. Kein Training, solange
ein Punkt rot ist.

### par.6.2 Stufe 1 (Stopp-Tor, kein Staerkebeleg)

* **n = 6 gepaarte Trainings-Seeds je Arm** (Seeds 1-6; Grundmenge: Trainingslaeufe; Einheit:
  ein Lauf = ein bester Checkpoint nach `brierbest`). Begruendung: der Seed bewegt die Metrik
  4- bis 6-mal staerker als jeder Knopf (CLAUDE.md, Abschnitt Infrastruktur) `[UEBERNOMMEN]`;
  n = 6 ist das kleinste n, bei dem der exakte Vorzeichentest p < 0,05 erreichen kann
  (2 x 0,5^6 = 0,031) `[HERLEITUNG]`.
* **Metriken** (Grundmenge: Val-Split des festgeschriebenen Fensters, Val-Split-Seed fest;
  Einheit: mittlerer Verlust je Sample): Value-Brier (WDL), Policy-Kreuzentropie, Punkte-MSE.
  Je Seed gepaarte Differenz `fs_entity - fs_2d`.
* **Aenderung der Einheit (Nutzer-Entscheid 2026-11-22, registriert nach Seed 1 und BEVOR
  ein Wert von Seed 2-6 gelesen wurde):** je Lauf zaehlt fuer jede Metrik ihr EIGENER bester
  Checkpoint ueber die 12 Epochen: Value-Brier am Brier-Minimum (`brierbest`), Policy-
  Kreuzentropie am Minimum von Policy-Val, Punkte-MSE an seinem Minimum. Grund: der Value
  ueberanpasst kalt ab Epoche 1, `brierbest` haette die Policy nach einer Epoche gewertet
  (Befund Seed 1 in par.7, Kostentor). Seed 2 lief zum Zeitpunkt der Aenderung bereits,
  seine Ausgabe war ungelesen. Die Abbruch- und GO-Regel unten bleibt wortgleich.
* **STOP**, wenn `fs_entity` in Value-Brier UND Policy-Kreuzentropie im gepaarten Mittel
  schlechter ist (Richtung, unabhaengig von Signifikanz). Das ist die 2D-Abbruchregel in
  derselben Form.
* **GO zur Arena** in jedem anderen Fall. Ein Offline-Vorsprung ist ausdruecklich KEIN
  Staerkebeleg: beim 2D-Encoder standen die Orakel 6/6 und die Arena war ein Wash (par.1). Die
  Orakel-Metriken (`prior_mass_on_oracle_top3`, `kendall_tau_policy_vs_oracle_q`) werden
  mitberichtet, aber nicht entschieden: ihre Validierung (7/7) stammt aus der v16-Aera
  `[UEBERNOMMEN, Memory project_oracle_metrics_validated]`, die Uebertragbarkeit auf einen neuen
  Trunk ist `[UNGEPRUEFT]`.

### par.6.3 Stufe 2

* **Gepaarte Arena, 2 Arena-Seeds x 200 Paare = 800 Partien** (Grundmenge: Partien
  `fs_entity` gegen `fs_2d`, Seitentausch je Paar; Einheit: Partie, Sieg = 1, Remis = 0,5).
* **Blockgroesse 5 in jeder Arena**, ausdruecklich gesetzt, nie dem Werkzeug-Default getraut
  (Memory `feedback_block_size_5_all_arena_tools`); Auswertung auf Block-Ebene
  (`tools/gating_block_z.py`).
* **Entscheid** auf dem gepoolten Block-z beider Seeds: z >= +1,96 POSITIV; |z| < 1,96 WASH;
  z <= -1,96 NEGATIV. Beide Seeds muessen dasselbe Vorzeichen haben, sonst WASH unabhaengig vom
  gepoolten z.
* **Wanduhr-Zusatz: GESTRICHEN (Nutzer-Entscheid 2026-11-22, vor jeder Arena).** Er verlangte
  bei mehr als dem 1,5-fachen Inferenzpreis eine zweite Arena bei gleicher Wanduhr je Zug. Die
  Schwelle war nur ein Vorschlag (par.7, Kostenbudget), und die Frage gehoert nicht hierher: die
  Linie soll nicht im heutigen Suchrahmen in Produktion gehen (Nutzer: *"das war die gesamte idee
  hinter der neuen architektur, suche raus, gpu lastig fahren, tiling im netz
  beruecksichtigen"*). Stufe 2 ist damit ein reiner Architektur-Test bei gleichen Sims. Die
  Wanduhr-Frage stand danach in `PREREG_ppo_entity_training.md` bei P3; seit 2026-11-24 misst P3
  das Netz ohne Suche (dort par.5), damit laeuft das Netz in keiner Stufe mehr in der CPU-Suche.
* **Die sechs Standard-Kennzahlen** (CLAUDE.md, Abschnitt Standard-Kennzahlen) je Seite und als
  Differenz: Reihen-, Spalten-, Strafleistenauslastung, Punkte je Wertungsplatte, eigene Punkte,
  Margin. Partien laufen mit `--log-games`.
* Jedes Artefakt traegt den `laufzeit`-Block (`wanduhr_s`, `cpu_s`, `threads`, `s_je_partie`).

## par.7 Kosten

| Posten | Wert | Status |
|---|---|---|
| Netz-Inferenz am Self-Play-Gesamtaufwand (v19_2d, 600 Sims, 11 Threads, 30 Partien) | 62,0 % (3.002 s von 4.845 s Thread-Zeit, 1.314.962 Aufrufe) | `[UEBERNOMMEN]` `archive/history.md:7418-7436` |
| daraus Thread-Zeit je Netz-Aufruf (v19_2d) | rund 2,3 ms | `[HERLEITUNG]` 3.002 s / 1.314.962; v19-Aera, heute ungemessen |
| 2D-Aufschlag Inferenz gegen flach | 1,46x (Mikrobenchmark) bzw. 1,8x (nachgemessen) | `[UEBERNOMMEN]` `archive/history.md:7253-7270`; das Benchmark-Beispiel `latency_2d_vs_flat.rs` liegt nicht mehr in `engine/examples/` `[GEPRUEFT]` |
| 2D-Mehrpreis an der Self-Play-Zeit | rund 27,5 % | `[UEBERNOMMEN]` `archive/history.md:7456-7460` |
| Champion je Vorwaertspass | rund 4,2 Mio MAC | `[UEBERNOMMEN]` RESEARCH Abschnitt 1 |
| Attention-Trunk (2 Schichten, d = 64, 24 Tokens) | rund +2,5 Mio MAC (+60 %) | `[UEBERNOMMEN]` RESEARCH 3.2; bei 44 Tokens hoeher `[HERLEITUNG]` |
| Inferenzzeit Entity-Netz (tract, CPU) je Aufruf | Batch 1: 0,55 ms (tract 0.23) / 1,33 ms (0.21) gegen `fs_2d` 0,31 / 0,29 ms | `[GEMESSEN]` par.7c |
| Ein from-scratch-Training auf dem Champion-Fenster | | `[UNGEMESSEN]`; Warm-Start-Trainings lagen bei 63-72 min (RESEARCH Kostenkopf) `[UEBERNOMMEN]`, from scratch mit 40 Epochen ist nicht vergleichbar |
| Stufe 1 gesamt (12 Laeufe) | | `[UNGEMESSEN]`; Kostentor: erst eine Epoche je Arm messen, dann hochrechnen und dem Nutzer vorlegen |
| Stufe 2 (800 Partien @400 Sims) | | `[UNGEMESSEN]`; Tor-1-Seed mit 200 Paaren kostete 4.794-5.090 s (RESEARCH Kostenkopf) `[UEBERNOMMEN]`, mit anderem Netz nicht uebertragbar |

**Kostentor Stufe 1, gemessen 2026-11-22 (Seed 1 je Arm, Epoche 1, danach Pause per
Stopp-Datei; Zwischenstaende `models/alphazero_entity-s1-<arm>-seed1_resume.pth`, fortsetzbar mit
`--resume`).** Rezept `models/entity_stage1.recipe.json`, 2.832.807 Trainingszustaende
(identisch zu Tessas Training), CUDA, exklusiv (keine CPU-Nebenlast).

| Arm | Wanduhr gesamt | davon Laden | Epoche 1 | Value-Brier | Policy-Val | Val-R2 Value |
| --- | --- | --- | --- | --- | --- | --- |
| `fs_2d` | 532 s | 18 s Daten + 307 s Val-Satz (erstmals gebaut) | rund 207 s | 0,1976 | 1,46 | 0,437 |
| `fs_entity` | 262 s | 18 s Daten + 1 s Val-Satz (aus Cache) | rund 243 s | 0,1975 | 1,47 | 0,443 |

Wanduhren aus den Zeitstempeln von Manifest und Ausgabe (Einheit Sekunden, n = 1 Lauf je Arm);
"Epoche 1" ist Wanduhr minus Laden und enthaelt die Val-Auswertung. Der Entity-Trunk kostet je
Epoche rund das 1,17-Fache. Bezug: Tessas Training lag bei 174 s je Epoche (2.086,8 s / 12,
Warmstart, Manifest).

**Hochrechnung (Herleitung, nicht gemessen):** 12 Epochen `fs_2d` rund 42 min, `fs_entity` rund
49 min je Lauf; 6 Seeds je Arm nacheinander rund 9 h GPU. Zwei Laeufe zugleich auf der GPU
koennten das verkuerzen, ungemessen. Nach Epoche 1 liegen beide Arme gleichauf (Unterschiede
in der dritten Nachkommastelle, ein Seed); das sagt nichts ueber das Ende.

**Seed 1 vollstaendig, 12 Epochen je Arm (2026-11-22, Fortsetzung per `--resume`).** Werte aus
den Epochenzeilen der Trainingsausgabe (Grundmenge: Val-Split des Fensters, gleich in beiden
Armen; Einheit: mittlerer Verlust je Sample; n = 1 Lauf je Arm):

| Epoche | Brier `fs_2d` | Brier `fs_entity` | Policy-Val `fs_2d` | Policy-Val `fs_entity` |
| --- | --- | --- | --- | --- |
| 1 | **0,1976** | **0,1975** | 1,46 | 1,47 |
| 2 | 0,2014 | 0,1986 | 1,39 | 1,38 |
| 4 | 0,2044 | 0,2006 | 1,33 | 1,32 |
| 6 | 0,2056 | 0,2033 | 1,32 | 1,30 |
| 8 | 0,2082 | 0,2036 | 1,32 | 1,30 |
| 12 | 0,2090 | 0,2049 | 1,33 | 1,30 |

Befunde:

1. **Der Value-Kopf ueberanpasst in beiden Armen ab Epoche 1.** Brier steigt monoton, Val-R2
   Value faellt (`fs_2d` 0,437 auf 0,342, `fs_entity` 0,443 auf 0,370); die Policy lernt weiter
   bis etwa Epoche 7. Nicht architekturspezifisch: der kalte Praezedenzfall `v30-b01` (gleiches
   Rezept) hat sein Brier-Minimum bei Epoche 2 und steigt danach ebenfalls
   (`models/manifest_train_v30-b01_20260919_051955.json`, `epoch_history`) `[GEPRUEFT]`.
2. **Ab Epoche 2 liegt `fs_entity` in jeder Epoche in Brier UND Policy-Val vorn**, und es
   ueberanpasst langsamer (Brier-Anstieg Epoche 1 bis 12: +0,0074 gegen +0,0114). Ein Seed;
   die Seed-Streuung ist ungemessen.
3. **Die vorregistrierte Einheit trifft genau den Punkt, an dem beide gleichauf liegen.** par.6.2
   wertet je Lauf den `brierbest`-Checkpoint; der ist in beiden Armen Epoche 1. Dort: Brier
   -0,0001, Policy-Val +0,01 fuer `fs_entity` (nach Regel kein STOP, weil nicht beide schlechter).
   Die Policy ist bei Epoche 1 aber noch weit vom Ende (1,46 gegen 1,32): die Einheit vergleicht
   damit einen kaum trainierten Policy-Teil. **Offene Frage an den Nutzer, VOR den Seeds 2-6:**
   bleibt die Einheit `brierbest` (dann reichen 2-3 Epochen je Lauf), oder wird je Metrik ihr
   eigener bester Checkpoint gewertet (Brier am `brierbest`, Policy am besten Policy-Val)? Jede
   Aenderung wird hier registriert, bevor Seed 2 laeuft. **Entschieden 2026-11-22: je Metrik ihr
   bester Checkpoint (par.6.2).** Seed 1 damit: Brier 0,1976 / 0,1975 (Epoche 1), Policy-Val
   1,32 (`fs_2d`) / 1,30 (`fs_entity`), auf zwei Stellen aus der Ausgabe, erreicht ab Epoche 5.

**Laufzeiten Seed 1 (gebremst):** `fs_2d` 6.097,7 s, `fs_entity` 6.683,3 s Wanduhr (Manifeste).
Epochen 2-12 liefen neben dem Tessa-Self-Play (10 Threads, CPU), erlaubt nach der GPU-plus-CPU-
Regel, aber der CPU-gebundene Lader bremst: rund 506 s je Epoche (`fs_2d`) und 584 s
(`fs_entity`) gegen rund 207 s und 243 s exklusiv. Verhaeltnis Entity zu 2D bleibt 1,15. Die
Hochrechnung oben gilt nur fuer exklusive Laeufe.

**Stand nach Seed 2 (2026-11-22), Einheit je Metrik ihr bester Checkpoint (par.6.2).** Werte
aus `epoch_history` der vier Manifeste (`models/manifest_train_entity-s1-{fs_2d,fs_entity}-seed{1,2}_*.json`,
Feld `value_val_brier` und `policy_val_loss`, vier Stellen; Grundmenge: Val-Split des Fensters,
gleich in allen Laeufen; Einheit: mittlerer Verlust je Sample; n = 2 gepaarte Seeds je Arm):

| Seed | Brier `fs_2d` (Ep.) | Brier `fs_entity` (Ep.) | Diff | Policy-Val `fs_2d` (Ep.) | Policy-Val `fs_entity` (Ep.) | Diff |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 0,1976 (1) | 0,1975 (1) | -0,0001 | 1,3173 (7) | 1,2962 (8) | -0,0211 |
| 2 | 0,1991 (1) | 0,1976 (1) | -0,0015 | 1,3145 (7) | 1,2951 (7) | -0,0194 |

Beide Seeds: `fs_entity` in BEIDEN Metriken vorn. Die Policy-Differenz ist in beiden Seeds
etwa gleich gross (-0,021 / -0,019), die Brier-Differenz streut zwischen den Seeds staerker als
ihr Betrag (Seed-Streuung `fs_2d` allein 0,0015). Kein STOP nach der Regel; eine Aussage zum
Vorzeichentest gibt es erst bei n = 6. Punkte-MSE (Feld `points_val_loss`, Minimum je Lauf, in
allen vier Laeufen Epoche 1): Seed 1 0,0703 / 0,0698, Seed 2 0,0722 / 0,0694 (`fs_2d` / `fs_entity`),
ebenfalls beide Male `fs_entity` vorn.
Seed 2 im Verlauf wie Seed 1: Value ueberanpasst ab Epoche 1 in beiden Armen, Policy-Minimum bei
Epoche 7-8.

**Laufzeiten Seed 2 (gebremst):** `fs_2d` 5.588,0 s Wanduhr am Stueck, `fs_entity` 9.083,3 s
gesamt, davon 4.220 s fuer die Epochen 1-7 und 4.863,0 s fuer 8-12 nach Abbruch und `--resume`
(Manifeste). Beide liefen neben dem Tessa-Self-Play.

**Kostenbudget je Inferenz: GESTRICHEN (Nutzer-Entscheid 2026-11-22).** Der Absatz war ein
Vorschlag und ist nie bestaetigt worden; nach dem Nutzer-Entscheid zum Wanduhr-Zusatz (par.6.3)
hat er keinen Verbraucher mehr. Ohne Suche kostet ein Zug einen Netzaufruf, im PPO-Training laufen
die Aufrufe gebuendelt auf der GPU (`PREREG_ppo_entity_training.md` par.1 Punkt 3, par.3 Punkt 2);
der tract-Preis je Aufruf zaehlte danach nur noch fuer P3 dort (seit 2026-11-24 entfallen, P3 misst ohne Suche). Urspruenglicher Wortlaut, zur
Nachvollziehbarkeit: das Entity-Netz soll je
Netz-Aufruf hoechstens das 1,5-fache des groessengleichen `fs_2d` kosten, gemessen auf
demselben Wheel, gleiche Batchgroessen, exklusiv. Das liegt unter dem 1,8x-Aufschlag, den 2D
gegen flach hatte und der als Champion-Encoder getragen wurde. Darueber greift der
Wanduhr-Zusatz aus par.6.3.

## par.7a Lade-Test mit tract (gemessen 2026-11-22)

Werkzeuge: `tools/probes/entity_tract_smoke_export.py` (UNTRAINIERTE Mini-Entity-Netze nach ONNX,
Opset 13 wie `export_onnx.py`, Attention selbstgeschrieben aus MatMul und Softmax, Eingaenge
`tokens [n, T, 32]` und `state [n, 888]`, Koepfe policy/value/points, rund 1,07-1,11 Mio
Parameter) und `engine/examples/entity_tract_smoke.rs` (laedt wie `net.rs` mit konkreter
Batch-Groesse, `into_optimized().into_runnable()`, prueft gegen PyTorch, misst einthreadig).
Artefakt `evaluations/artifacts/entity_tract_smoke/tract_smoke_summary.json`.

**Laden und Paritaet: GRUEN.** tract-onnx 0.21 laedt jede Variante bis auf eine; die Ausgaben
weichen hoechstens 5e-7 von PyTorch ab. Die eine Ausnahme: Attention mit Reshape auf
batch x heads und 3D-MatMul bricht tracts Optimierer ab ("running pass ChangeAxes,
Incompatible reshape"). Exportform also beachten.

**Kosten: ROT gegen das Budget unten.** ms Wanduhr je Zustand, Batch 1 / 2 / 8 / 32, Faktor gegen
Tessa (`models/frozen_champions/v35-b16/model.onnx`, gleiche Messung):

| Netz | ms je Zustand | Faktor gegen Tessa |
| --- | --- | --- |
| Tessa (2D) | 0,445 / 0,315 / 0,306 / 0,242 | 1 |
| T = 44, d = 64, 2 Schichten, 4 Koepfe | 1,60 / 1,57 / 1,60 / 1,58 | 3,6 / 5,0 / 5,2 / 6,5 |
| dito, 3 Schichten | 2,35 / 2,31 / 2,33 / 2,34 | 5,3 / 7,3 / 7,6 / 9,7 |
| T = 98 (Zell-Variante), 2 Schichten | 6,80 / 6,72 / 6,68 / 6,80 | 15 / 21 / 22 / 28 |
| T = 98, 3 Schichten | 10,0 / 9,9 / 10,0 / 10,1 | 23 / 32 / 33 / 42 |

**Eingrenzung (T = 44, 2 Schichten):** Opset 17 statt 13: unveraendert (1,60). Ohne LayerNorm:
1,51. **Ohne Attention: 0,23**, also schneller als Tessa (Faktor 0,51 bei Batch 1). Ein Kopf statt
vier: 0,64 (Faktor 1,43 / 1,91 / 1,94 / 2,47). Vier Koepfe als vier getrennte Einzel-Attentions:
1,74, wie vier Koepfe. Die Kosten haengen also an der Attention selbst, wachsen mit der Zahl der
Koepfe und mit T (T = 98 rund 4,3-mal T = 44 bei 2,2-mal so vielen Tokens, also etwa
quadratisch), und tract gewinnt durch Batching nichts dazu (ms je Zustand bei Batch 32 wie bei
Batch 1), waehrend Tessa um den Faktor 1,8 gewinnt.

**Lesart (Herleitung):** an den Multiplikationen liegt es nicht; die Score-Produkte sind bei
T = 44 und 16 Dimensionen je Kopf winzig, und das Netz ohne Attention hat mehr MAC als sie. Der
Verdacht faellt auf tracts Softmax und Attention-Kette bei kleinen Matrizen; nicht profiliert.

**Folgen:**

- Das Budget "hoechstens 1,5-fach" (unten) halten in dieser Form nur Varianten mit einem Kopf und
  nur bei Batch 1 (1,43). Blattbewertungen laufen laut Kommentar `net_mcts.rs:4040-4045` als
  Batch 1 (ein Pass) oder Batch 2 (`eval_pair`); ein Sammel-Faden (`net_batcher.rs`) kann groessere
  Batches bilden, ob er bei Tessa an ist, ist nicht nachgesehen. Bei Batch 2 waere auch ein Kopf
  schon 1,9-fach.
- Die Zell-Variante (T = 98), die Seitenarm T fuer T1 und T2 als Pflicht setzt (par.5b), kostet
  15- bis 42-mal Tessa und ist mit tract 0.21 so nicht tragbar.
- Moegliche Auswege, alle UNGEPRUEFT: (a) eine neuere tract-Version (Abhaengigkeitswechsel in der
  Engine, danach Anker-Invarianz); (b) eine andere Attention-Form (wenige Abfrage-Tokens statt
  aller gegen alle, Attention nur innerhalb von Gruppen, z. B. je Kuppel 36 Zellen, oder eine
  Variante ohne Softmax); (c) Inferenz ueber ONNX Runtime statt tract (die `ort`-Crate liegt schon
  als optionale Abhaengigkeit fuer eine Sonde in `engine/Cargo.toml`), ein Eingriff in den
  Produktionspfad; (d) ein Netz ohne Attention, das die Objektstruktur anders abbildet (z. B.
  geteilte Gewichte je Token-Typ plus Pooling, "Deep Sets"): ohne Attention lag die Variante bei
  0,23 ms.
- Stufe 1 (Offline-Training) beruehrt das nicht; die Kosten zaehlen erst fuer Self-Play und Arena.
  Trotzdem entscheidet dieser Befund mit, welche Variante sich zu trainieren lohnt.

## par.7b Auswege aus par.7a gemessen (2026-11-22, 01:15-01:45)

**Ausweg (a), neuere tract-Version: TRAEGT.** Eigener Test-Crate `tools/tract_version_probe/`
(Kopie des Messprogramms, `tract-onnx = "=0.23.10"`, die Engine bleibt auf 0.21.17); dieselben
ONNX-Dateien, dieselbe Messung. Artefakt
`evaluations/artifacts/entity_tract_smoke/tract_0_23_results.jsonl`.

| Netz | ms je Zustand, Batch 1 / 2 / 8 / 32 | Faktor gegen Tessa unter 0.23 |
| --- | --- | --- |
| Tessa (2D) | 0,424 / 0,425 / 0,332 / 0,270 | 1 |
| T = 44, 2 Schichten, 4 Koepfe | 0,521 / 0,458 / 0,446 / 0,437 | 1,23 / 1,08 / 1,34 / 1,62 |
| dito, Attention mit Reshape (unter 0.21 nicht ladbar) | 0,468 / 0,479 / 0,461 / 0,471 | 1,10 / 1,13 / 1,39 / 1,74 |
| T = 44, 3 Schichten | 0,612 / 0,637 / 0,692 / 0,615 | 1,44 / 1,50 / 2,08 / 2,28 |
| T = 44, 1 Kopf | 0,321 / 0,295 / 0,256 / 0,274 | 0,76 / 0,69 / 0,77 / 1,01 |
| T = 98, 2 Schichten | 1,156 / 1,018 / 1,070 / 1,213 | 2,73 / 2,40 / 3,22 / 4,49 |
| T = 98, 2 Schichten, gruppiert (Zellen je Kuppel, Rest unter sich) | 0,898 / 0,901 / 0,874 / 0,872 | 2,12 / 2,12 / 2,63 / 3,23 |
| T = 98, 3 Schichten | 1,551 / 1,467 / 1,462 / 1,613 | 3,66 / 3,45 / 4,40 / 5,97 |
| T = 44 ohne Attention | 0,190 / 0,165 / 0,141 / 0,128 | 0,45 / 0,39 / 0,42 / 0,47 |

Alle Varianten laden unter 0.23, Paritaet gegen PyTorch hoechstens 5e-7.

**Erster Vergleich (ein Eingang, vor dem echten Wechsel):** derselbe feste Eingang (Batch 2, Modus `dump` in beiden
Messprogrammen) ergibt in allen 7 Ausgaengen (992 Werte) exakt dieselben Zahlen wie unter 0.21.
Das ist EIN Eingang bei EINER Batch-Groesse; fuer einen Wechsel der Engine reicht es nicht,
sondern ist die Voraussetzung, ihn ernsthaft zu pruefen (Paritaets-Fixture, Golden-Probe des
eingefrorenen Champions, Anker-Invarianz).

**Nachpruefung beim echten Wechsel (2026-11-22, 01:25-02:30): Tessa ist unter 0.23 NICHT
bitgleich.** Die Engine wurde auf 0.23 umgestellt (nur Typ-Alias und Ausgabe-Auslesen in
`net.rs`), das Wheel neu gebaut und Tessa-Self-Play mit denselben Seeds wiederholt (10 Partien
@400, threads 1, Spec `v35-b16_brierbest`; Artefakte unter
`evaluations/artifacts/tract_upgrade_repro/`, Vergleich mit `tools/probes/generator_repro_probe.py`).
In den 8 vergleichbaren Partien (1.575 Records; die Referenz hatte 2 Partien wegen des
Chunk-Notdeckels mit neuem Seed nachgeholt) sind alle Zustaende und Zuege identisch, aber
Policy-Wahrscheinlichkeiten weichen um bis zu 3,7e-6, Wurzelwerte und `bootstrap_value` um bis zu
1,2e-7 ab (669 Records). `cargo test --release`: 863 gruen, 1 rot, naemlich
`net_parity_hash_matches_champion_fixture` (got e11830e1eba4dd33, want f9892cce9c5176f0). Anker-
Invarianz (hv4, netzlos): GRUEN (`anchor_v2_drift_live_wheel_20261122_tract023.json`). Nebenbei:
41,6 s je Partie gegen 56,0 s unter 0.21 (threads 1, je ein Lauf, der 0.21-Lauf mit Neustart
eines Chunks, also nur als Hinweis).

**Folge:** der Wechsel liegt als Commit auf dem Branch `tract-0.23`, NICHT auf main; main bleibt
auf 0.21, das 0.21-Wheel ist wieder installiert. Ob der Wechsel kommt und die Paritaets-Fixture
bewusst neu gesetzt wird, ist Nutzer-Entscheid. Der eingefrorene Champion ist davon unberuehrt
(eigenes Wheel im Artefakt). Fuer das Offline-Training der Stufe 1 ist tract ohne Belang.

**Ausweg (b), andere Attention-Form:** unter 0.23 bringt die Gruppierung der Zell-Variante rund
22 % (0,90 statt 1,16 ms bei Batch 1); ein Kopf statt vier halbiert die Kosten. Weitere Formen
(wenige Abfrage-Tokens, ohne Softmax) nicht gemessen, weil (a) die Slot-Variante schon ins Budget
bringt.

**Ausweg (c), ONNX Runtime:** nicht gemessen, aus demselben Grund.

**Folge fuer den Stufenplan (Vorschlag):**

- Stufe 0 bekommt als ersten Schritt den Wechsel der Engine auf tract 0.23, als eigener Commit
  mit Nachweis, dass Tessa sich nicht bewegt: Netz-Paritaet ueber viele Eingaenge und beide
  Batch-Pfade, Golden-Probe des eingefrorenen Champions, Anker-Invarianz (hv4, netzlos, sollte
  unberuehrt sein), ein kurzes Tessa-Self-Play Record fuer Record gegen 0.21.
- Stufe-1-Arm `fs_entity`: T = 44, 2 Schichten, 4 Koepfe (1,1- bis 1,6-fach, bei Batch 1 und 2
  im Budget von 1,5).
- Zell-Variante fuer Seitenarm T: gruppiert, 2,1- bis 3,2-fach, ueber dem Budget; ob das fuer T
  hingenommen wird, ist Nutzer-Entscheid vor T1. (Nachtrag 2026-11-22: das Budget ist gestrichen,
  par.6.3; der Faktor ist damit kein Tor mehr, nur eine Kostenzahl fuer Laeufe mit Suche.)

## par.7c Stufe 0: Inferenzkosten des trainierten Netzes (gemessen 2026-11-22)

Gemessen wurden die TRAINIERTEN Netze aus Stufe 1, Seed 2, jeweils der `_best`-Checkpoint: `alphazero_entity-s1-fs_entity-seed2_best.onnx` (T = 36 Zell-Tokens, d = 48, 2 Bloecke, 4 Koepfe) und
`alphazero_entity-s1-fs_2d-seed2_best.onnx`, dazu Tessa (`alphazero_v35-b16_brierbest.onnx`). Werkzeug:
`engine/examples/entity_tract_smoke.rs` im Modus `planes`, weil das Entity-Netz dieselben Eingaenge hat
wie Tessa. tract einthreadig, 20 Aufwaermlaeufe, danach je 2 s Wanduhr. Gemessen wurde exklusiv, vor dem
Start der Seeds 3-6 und ohne andere Last. Die Messung unter 0.23 lief aus einem abgetrennten Worktree auf
Commit `eeb46fcc` (Branch `tract-0.23`). n = 1 Messfenster je Zelle; Einheit: ms je Zustand
(Aufrufzeit geteilt durch Batch).

| Netz | tract | Batch 1 | Batch 2 | Batch 8 | Batch 32 |
| --- | --- | --- | --- | --- | --- |
| Tessa | 0.21 | 0,430 | 0,382 | 0,345 | 0,272 |
| `fs_2d` Seed 2 | 0.21 | 0,290 | 0,289 | 0,277 | 0,241 |
| `fs_entity` Seed 2 | 0.21 | 1,331 | 1,268 | 1,224 | 1,192 |
| Tessa | 0.23 | 0,308 | 0,434 | 0,317 | 0,271 |
| `fs_2d` Seed 2 | 0.23 | 0,311 | 0,311 | 0,292 | 0,266 |
| `fs_entity` Seed 2 | 0.23 | 0,548 | 0,494 | 0,416 | 0,411 |

Verhaeltnis Entity zu `fs_2d`: unter 0.21 4,6- bis 4,9-fach; unter 0.23 1,76 (Batch 1), 1,59 (2),
1,42 (8), 1,55 (32). Der Wert fuer Tessa bei Batch 2 unter 0.23 (0,434) faellt aus der Reihe; mit
nur einem Messfenster ist ein Ausreisser nicht auszuschliessen.

Lesart:

- Unter tract 0.21, dem Stand von main, ist das Netz mit rund dem 4,7-fachen klar ueber dem
  vorgeschlagenen Budget von 1,5. Ohne den Wechsel auf 0.23 ist die Linie nicht bezahlbar.
- Unter 0.23 liegt es zwischen 1,4- und 1,8-fach. In der Suche ist `BATCH_ROOT_EXPANSION` aus
  (`engine/src/net_mcts.rs:2546`). Dass die Suche darum je Zustand mit Batch 1 bewertet, ist
  `[HERLEITUNG, ungeprueft]`; trifft es zu, ist 1,76 der massgebliche Wert und liegt ueber dem
  Budget, aber unter den 1,8 des 2D-Aufschlags gegen flach (par.7).
- Das trainierte Netz ist teurer als das untrainierte Mini-Netz aus par.7b (T = 44, d = 64:
  1,1- bis 1,6-fach). Die Bauform ist eine andere, ein direkter Vergleich ist darum nur grob.
- **Entschieden 2026-11-22:** Budget und Wanduhr-Zusatz gestrichen (par.6.3), keine Verkleinerung
  vor der Arena. Die Zahlen oben bleiben als Messung stehen (fuer P3 der PPO-Prereg seit 2026-11-24
  nicht mehr gebraucht, P3 misst ohne Suche); die Woerter "ueber dem Budget" in dieser Lesart beziehen sich auf den gestrichenen
  Vorschlag.

## par.8 Offene Fragen

1. **tract-Operatoren:** beantwortet 2026-11-22 (par.7a, par.7b): unter tract 0.21 ist die
   Attention 3,6- bis 42-mal so teuer wie Tessas Netz; unter tract 0.23 liegt die Slot-Variante
   beim 1,1- bis 1,6-Fachen; Tessa ist dort aber nicht bitgleich (Paritaets-Fixture rot, par.7b).
2. **Policy und Permutation:** die 414 Aktionen sind an Fabrik- und Reihen-Positionen gebunden.
   Reicht der feste Policy-Kopf auf dem gepoolten Vektor, oder braucht es eine Policy, die aus
   den Token-Ausgaben liest (Aktion = Paar Fabrik x Reihe)? Letzteres waere die
   ungebaute "faktorierte Policy-/Action-Attention" aus `EXTERNAL_REVIEW_2026-08-08.md:361` und
   wuerde die Ausgabeform nicht aendern, nur ihre Herkunft. Fuer Stufe 1 bleibt der feste Kopf.
3. **Korpus:** beantwortet 2026-11-22: das Fenster des Champions ist `data/window_v35_b09.txt`
   (laut `models/manifest_train_v35-b16_20261009_041044.json`, `cli_args.file_list`); alle 1.600
   Dateien liegen im Baum `[GEPRUEFT]`. Der Monolith `data/.cache_58500785fe54.h5` ist geloescht und
   muss neu gebaut werden; seit 2026-11-21 schreibt der Cache-Bau gzip statt lzf (h5py-3.16-Absturz,
   `docs/pitfalls.md`), der Inhalt ist davon unberuehrt.
4. **From scratch gegen Warm-Start:** ein from-scratch-Netz liegt erfahrungsgemaess weit unter
   der Warm-Start-Linie (v14: rund 220 Elo, `PREREG_2d_encoder.md` Abschnitt Arme)
   `[UEBERNOMMEN]`. Ein POSITIV in Stufe 2 sagt also nichts ueber den Abstand zu Tessa; dafuer
   braucht es den Warm-Start-Weg in einer Folge-Prereg, und fuer den gibt es keinen
   Entity-Checkpoint zum Warmstarten.
5. **E1-Einpass-Konsum:** der Champion bewertet laut `PREREG_evaluator_pretests.md` Zeile 1 mit
   E1 an `[GEPRUEFT am Kopf]`; ob die Zahl der Netz-Aufrufe je Blatt damit 1 ist und die
   Kostenrechnung par.7 darauf beruht, ist im Code nicht nachgesehen `[UNGEPRUEFT]`.
6. **Token-Variante:** Slot-Tokens (44) oder Zell-Tokens (98)? Stufe 1 faehrt die Slot-Variante;
   die Zell-Variante dort nur auf Nutzer-Entscheid als dritter Arm. Fuer Seitenarm T (T1, T2) ist
   die Zell-Variante Pflicht (par.5b, Netzform, 2026-11-22).
7. **Ist ein grosser Elo-Sprung realistisch?** Die Literatur (par.1) spricht eher fuer kleine
   Gewinne einer Trunk-Aenderung bei fester, kleiner Objektmenge. Diese Prereg verspricht
   keinen Sprung; sie misst, ob der neue Trunk ueberhaupt einen Vorsprung hat.
8. **Seitenarm T (par.5b):** beantwortet 2026-11-22, siehe par.5b "Was der heutige
   Stichentscheid bewertet".
9. **Andere Modelle als MCTS plus Netz, mit mehr GPU-Last (Nutzer 2026-11-22):** *"vielleicht sind
   auch andere modelle als mcts+netz zielfuehrend. ich wuerd die gpu mehr auslasten, das ist
   derzeit aber nur beim training moeglich"*. Der Weg "dieselbe Suche, Netz auf der GPU" ist
   gemessen und geschlossen (`PREREG_gpu_inference_path.md`, Kopf: bestes Ergebnis 1,255-fach,
   keine Wiedervorlage). Offen und NICHT vorregistriert, alles ungeprueft: (a) Verfahren fuer
   verdeckte Information mit Suche ueber Verteilungen statt ueber eine gezogene Welt (ReBeL,
   Student of Games); dafuer spricht der Befund aus
   `PREREG_deep_search_disagreement_precheck.md` par.8, dass die Einzelwelt-Suche ueber
   Determinisierungen selbst instabil ist; (b) ein grosses Entity-Netz ohne Suche, trainiert auf
   Korpus und Suchzielen, spaeter mit Verstaerkungslernen in vielen parallelen Partien auf der
   GPU; (c) Batch-Suche ueber viele Partien zugleich mit einem groesseren Netz (beruehrt den
   geschlossenen Weg, nur der Vollstaendigkeit halber). (b) knuepft direkt an diese Prereg an.

## par.9 Ergebnis Stufe 1 (registriert 2026-11-22): GO zur Arena

Auswertung: `tools/probes/entity_stage1_eval.py`, Artefakt
`evaluations/artifacts/entity_stage1_eval_20261122.json`. Je Lauf zaehlt fuer jede Metrik ihr
eigener bester Checkpoint (par.6.2). Grundmenge: Val-Split des Fensters, gleich in allen 12
Laeufen; Einheit: mittlerer Verlust je Sample; n = 6 gepaarte Seeds; Differenz `fs_entity - fs_2d`
(negativ = Entity besser). Werte in Klammern: Epoche des besten Checkpoints.

| Seed | Brier 2D / Entity | Diff | Policy-Val 2D / Entity | Diff | Punkte-MSE 2D / Entity | Diff |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 0,1976 (1) / 0,1975 (1) | -0,0001 | 1,3173 (7) / 1,2961 (8) | -0,0212 | 0,0703 / 0,0697 | -0,0006 |
| 2 | 0,1991 (1) / 0,1976 (1) | -0,0015 | 1,3145 (7) / 1,2951 (7) | -0,0194 | 0,0722 / 0,0694 | -0,0028 |
| 3 | 0,1994 (1) / 0,1970 (1) | -0,0024 | 1,3194 (6) / 1,2916 (8) | -0,0278 | 0,0725 / 0,0707 | -0,0018 |
| 4 | 0,1970 (1) / 0,1967 (1) | -0,0003 | 1,3159 (7) / 1,2944 (8) | -0,0215 | 0,0706 / 0,0703 | -0,0003 |
| 5 | 0,1986 (1) / 0,1965 (1) | -0,0021 | 1,3163 (8) / 1,2916 (7) | -0,0247 | 0,0715 / 0,0696 | -0,0019 |
| 6 | 0,1986 (1) / 0,1978 (1) | -0,0008 | 1,3160 (7) / 1,2928 (9) | -0,0232 | 0,0717 / 0,0705 | -0,0012 |

Punkte-MSE: bestes Epoche 1 in allen 12 Laeufen.

| Metrik | mittlere Diff | sd der Diff | Entity besser | exakter Vorzeichentest, zweiseitig |
| --- | --- | --- | --- | --- |
| Value-Brier | -0,00121 | 0,00095 | 6 / 6 | p = 0,031 |
| Policy-Kreuzentropie | -0,02297 | 0,00298 | 6 / 6 | p = 0,031 |
| Punkte-MSE | -0,00143 | 0,00093 | 6 / 6 | p = 0,031 |

**Verdikt nach par.6.2: GO zur Arena.** Die Regel kennt nur STOP (beide schlechter) und GO; dass
alle drei Metriken in allen sechs Seeds in dieselbe Richtung gehen, ist das kleinste n, bei dem der
Vorzeichentest p < 0,05 erreichen kann (par.6.2). Der Policy-Vorsprung ist rund achtmal so gross
wie seine Streuung ueber die Seeds; der Brier-Vorsprung ist klein (0,0012, rund 0,6 Prozent des
Niveaus) und liegt in jedem Seed bei Epoche 1, wo der kalte Value am besten ist.

Was das NICHT sagt (par.6.2): ein Offline-Vorsprung ist kein Staerkebeleg; beim 2D-Encoder standen
die Orakel 6/6, und die Arena war ein Wash (par.1). Die Orakel-Metriken
(`prior_mass_on_oracle_top3`, `kendall_tau_policy_vs_oracle_q`) sind noch nicht berechnet; par.6.2
verlangt sie mitberichtet, nicht entschieden. Nachtrag offen.

**Laufzeiten:** Seeds 3-6 liefen exklusiv: `fs_2d` 2.249,7-2.431,3 s, `fs_entity` 2.812,0-2.855,0 s
Wanduhr je Lauf (Manifeste; `fs_2d` Seed 3 mit einer Unterbrechung und `--resume`), also rund 186
gegen 233 s je Epoche, Entity zu 2D 1,25. Seeds 1-2 siehe par.7 (gebremst).

**Offen vor Stufe 2 (Nutzer-Entscheid):** welcher Checkpoint spielt die Arena. "Bester" in par.5
ist seit der Einheit "je Metrik ihr bester Checkpoint" mehrdeutig: `brierbest` ist ueberall
Epoche 1 (Policy kaum trainiert), der Policy-beste Epoche 6-9. Vorschlag: `_best` (bestes
`val_combined`), in beiden Armen gleich, und der Seed mit dem besten `val_combined` je Arm. Wird
VOR der Arena hier registriert.

**Entschieden 2026-11-22 (Nutzer: "Ja, _best"), VOR jeder Arena-Partie:** je Arm der
`_best`-Checkpoint des Seeds mit dem kleinsten `val_combined` (Manifeste, `epoch_history`):
`fs_2d` Seed 2, Epoche 7, `val_combined` 1,39743 (`models/alphazero_entity-s1-fs_2d-seed2_best.onnx`);
`fs_entity` Seed 5, Epoche 7, 1,37274 (`models/alphazero_entity-s1-fs_entity-seed5_best.onnx`).
Durchfuehrung von Stufe 2 nach par.6.3: `tools/paired_gating.py --fixed-length --max-pairs 200
--block-size 5 --sims 400 --log-games --no-promote-winner`, Spec `models/v35-b16_brierbest.spec.json`
auf beiden Seiten, Arena-Seeds 20265001 und 20265002 (im Baum sonst unbenutzt, gegrept), Engine
auf main (tract 0.21; das Netz laedt dort mit hoechstens 1,4e-7 Abweichung zu PyTorch, par.3
Bauvermerk). Auswertung mit `tools/gating_block_z.py`, gepoolter Block-z beider Seeds.


## par.10 Diagnose-Arena: Entity gegen Tessa (registriert 2026-11-23, VOR jeder Partie)

**Zweck: Diagnose, kein Tor.** Wo steht das Startnetz der Folgeschritte (Seitenarm T, PPO) gegen
den Champion? Das Entity-Netz in dieser Form ist Basis, kein Nachfolger-Kandidat (Nutzer
2026-11-23); das Ergebnis hat keine Folge fuer Tessa (Modell, Spec, Tiling-Pfad bleiben) und keine
Promotion. Freigabe der Arena: Nutzer 2026-11-23, "mit Fruehstopp".

**Aufbau:** `models/alphazero_entity-s1-fs_entity-seed5_best.onnx` (A) gegen
`models/alphazero_v35-b16_brierbest.onnx` (B, Tessa), Spec `models/v35-b16_brierbest.spec.json`
auf beiden Seiten, 400 Sims, Blockgroesse 5, `--log-games --no-promote-winner --resume`, OHNE
`--fixed-length`: der SPRT des Werkzeugs stoppt an seinen Schranken (p0 0,5, p1 0,65, alpha = beta
= 0,05, Schranken +-2,944; `tools/paired_gating.py:244-246`), Deckel 200 Paare je Seed.
Arena-Seeds 20265301 und 20265302 (im Baum sonst unbenutzt, gegrept), beide laufen, jeder mit
eigenem Fruehstopp.

**Lesart:** Grundmenge Partien A gegen B mit Seitentausch je Paar, Einheit Partie (Sieg 1, Remis
0,5). Berichtet werden je Seed SPRT-Ausgang und Block-z, gepoolt der Block-z
(`tools/gating_block_z.py`), dazu die sechs Standard-Kennzahlen. Untere Schranke heisst: Entity
spielt nicht auf dem Niveau p1 gegen Tessa; der Block-z sagt, wie weit darunter. Wegen
unterschiedlicher Laengen je Seed (Fruehstopp) ist der gepoolte Block-z nur beschreibend.

## par.11 Ergebnis Stufe 2 (registriert 2026-11-23): POSITIV

Durchfuehrung wie in par.9 registriert (feste Laenge 200 Paare je Seed, Blockgroesse 5, 400 Sims,
Tessas Spec auf beiden Seiten). Grundmenge: Partien fs_entity (A) gegen fs_2d (B), Seitentausch
je Paar; Einheit: Partie; Block = 5 Paare = 10 Partien. Artefakte
`evaluations/artifacts/entity_stage2_arena_seed20265001.json` und `..._seed20265002.json`,
Block-z aus `tools/gating_block_z.py`.

| Arena-Seed | Partien | A : B | A-Anteil | A fegt / B fegt / geteilt (Paare) | Block-z (40 Bloecke) |
|---|---|---|---|---|---|
| 20265001 | 400 | 228 : 172 | 0,570 | 65 / 37 / 98 | +3,12 |
| 20265002 | 400 | 246 : 154 | 0,615 | 70 / 24 / 106 | +5,63 |
| gepoolt | 800 | 474 : 326 | 0,5925 | 135 / 61 / 204 | **+6,05** (80 Bloecke, sd 0,137) |

**Verdikt par.6.3: POSITIV** (gepoolter Block-z >= +1,96, beide Seeds positiv). Der SPRT
(nur mitgeschrieben) stand am Ende bei LLR +3,86 und +9,81.

Punkte je Partie (Artefakt-Mittel, Einheit Endstand je Partie und Seite): Seed 1 A 52,52 gegen
B 46,65, Seed 2 A 53,25 gegen B 47,20; Strafleiste A 9,47 / 9,46 gegen B 11,14 / 11,85.

**Sechs Standard-Kennzahlen** (`tools/probes/paired_arena_standard_metrics.py`, Artefakt
`evaluations/artifacts/standard_metrics_entity_stage2_20261123.json`; dazu
`plate_points_entity_stage2_20261123.json`, `arena_columns_entity_stage2_arena_seed2026500{1,2}.json`,
`points_anatomy_stage2_20261123.json`). Grundmenge: Bretter je Modell, n = 800 je Seite gepoolt
(Plattenkriterien: nur Partien mit aktivem Kriterium); Einheit je Partie; D = A - B je Paar
gemittelt, SE auf 80 Bloecken a 5 Paare. Volle Spalten zusaetzlich unabhaengig aus `score_geo`
nachgerechnet (0,980/0,795 und 0,995/0,8775 je Seed).

| Kennzahl | A | B | D +- SE_Block |
|---|---|---|---|
| Reihen: Tiling-Platzierungen je Partie | 16,36 | 15,98 | +0,38 +- 0,07 |
| Reihen: Anteil Ziel Reihe 4-6 / Reihe voll nach Entnahme | 0,540 / 0,447 | 0,536 / 0,446 | +0,004 / +0,001 (flach) |
| Spalten: volle Spalten | 0,988 | 0,836 | +0,151 +- 0,035 |
| Spalten: >= 3 / >= 4 Zellen | 3,25 / 2,28 | 3,12 / 2,17 | +0,13 / +0,12 (+- 0,03) |
| Strafleiste: Strafpunkte `total_floor` | 9,47 | 11,49 | -2,03 +- 0,38 |
| Strafleiste: unplatzierbare Musterreihen am Rundenende | 0,94 | 1,19 | -0,25 +- 0,05 |
| Platte Vertikale Reihen (n = 304) | 7,48 | 6,24 | +1,24 +- 0,46 |
| uebrige Kriterien (Aeussere, Ecken, Mehrfarbig, Spezial, Horizontal, Diagonal, Farbenreich) | | | alle \|D\| <= 0,24 |
| Endwertung gesamt | 7,62 | 7,16 | +0,46 +- 0,26 |
| eigene Punkte | 52,88 | 46,92 | +5,96 +- 0,69 |
| Margin | +5,96 | -5,96 | +11,92 +- 1,39 |

Lesart: der Vorsprung kommt aus Spaltenvollendung (Vertikale Reihen), mehr platzierten Steinen
im Tiling (Reihen 2-4) und weniger Strafleiste (weniger unplatzierbare Reihen); die Reihenwahl im
Drafting ist praktisch gleich. Chip-Einsatz: in der Arena nicht geloggt (`self_play.rs:7501`).

**Laufzeit** (Artefakte, 10 Threads): Seed 1 11.227,6 s Wanduhr (28,1 s je Partie), Seed 2
15.074,0 s (37,7 s je Partie). Neben der Arena liefen Auswertungen dieser Sitzung (Punkte-Anatomie,
Auswahltests der T-V-Sonde; vom Nutzer erlaubte Nebenlast). Welcher Seed wie stark betroffen war,
ist `[NICHT EINZELN BELEGT]`; beide Raten gelten als gebremst und taugen nicht als Planungsgroesse.

**Was das sagt und was nicht:** bei gleicher Suche und gleichen Eingaengen ist der Attention-Trunk
dem Conv-Trunk klar ueberlegen (anders als beim 2D-Encoder, par.1: dort Orakel 6/6, Arena Wash).
Beide Netze sind kalt trainiert; ueber das Verhaeltnis zu Tessa sagt Stufe 2 nichts (dafuer
par.10, Diagnose). Das Entity-Netz ist Basis fuer Seitenarm T und die PPO-Linie
(`PREREG_ppo_entity_training.md`), kein Nachfolger-Kandidat in dieser Form.

## par.12 Ergebnis Diagnose-Arena gegen Tessa (registriert 2026-11-23)

Durchfuehrung wie in par.10 registriert. Beide Seeds stoppten an der unteren SPRT-Schranke nach
je 4 Bloecken (20 Paare, 40 Partien). Grundmenge Partien fs_entity Seed 5 `_best` (A) gegen Tessa
(B), Einheit Partie; Artefakte `evaluations/artifacts/entity_vs_tessa_arena_seed2026530{1,2}.json`.

| Arena-Seed | Partien | A : B | A fegt / B fegt / geteilt | LLR | Block-z | Punkte A / B | Strafleiste A / B |
|---|---|---|---|---|---|---|---|
| 20265301 | 40 | 11 : 29 | 1 / 10 / 9 | -3,30 | -3,00 | 47,35 / 61,08 | 12,03 / 7,15 |
| 20265302 | 40 | 11 : 29 | 1 / 10 / 9 | -3,30 | -4,70 | 50,85 / 61,25 | 9,70 / 8,08 |
| gepoolt | 80 | 22 : 58 | 2 / 20 / 18 | | -5,46 (8 Bloecke, beschreibend) | 49,1 / 61,2 | 10,9 / 7,6 |

Befund: das kalt trainierte Entity-Netz liegt klar unter Tessa, rund 12 Punkte je Partie
(Artefakt-Mittel). Die gleichen Siegzahlen in beiden Seeds sind Zufall (verschiedene Partien,
verschiedene Punktmittel). Lesart: das Netz hat dieselben Daten wie Tessa gesehen
(par.5, Fenster `window_v35_b09`), aber nur 12 kalte Epochen statt der Warmstart-Kette, an deren
Ende Tessa steht; wie viel des Abstands daran liegt und wie viel an der Architektur, ist
`[NICHT GEMESSEN]` (das kalte 2D-Netz spielte nie gegen Tessa). Folge: keine; Basis fuer die
erste Generation (`PREREG_ppo_entity_training.md` par.2a). Die sechs Standard-Kennzahlen sind
wegen des Fruehstopps (80 Partien) nicht ausgewertet; Punkte und Strafleiste oben aus den
Artefakt-Mitteln. Laufzeit: 984,5 s und 988,0 s Wanduhr je Seed, 10 Threads, rund 24,6 s je Partie.

## par.13 Ergebnis Pilot T-V (registriert 2026-11-23): Seitenarm T ohne eigenen Bau

Lauf `tools/chains/tv_pilot.ps1`, Artefakt `evaluations/artifacts/tv_pilot_20261123/`
(`decisions.jsonl`, `playouts.jsonl`, `report.json`, `playout_meta_1795423674.json`). Tessa gegen
Tessa @400 mit Tessas Spec, deterministisch, ohne Wurzelrauschen, `M = 8` je Kandidat.

- **Auswahl:** Grundmenge Tiling-Entscheide der ersten Korpusdatei
  (`selfplay_v35-b16-policy-s400_*`, Datei 1 von 400); 46 gesehen, 20 mit Alternative (Runde 1:
  1, Runde 2: 11, Runde 3: 8), 2 mit gespieltem Zug ausserhalb der Kandidaten. 63 Kandidaten.
- **Ergebnis (Einheit Entscheide, n = 20):** "Investition gefunden" in 1 (5 Prozent), Runde 3;
  mittlerer Margin-Gewinn dort +15,9 Punkte. Punkteabstand Alternative gegen Referenz im Mittel
  3,09, hoechstens 13. Nach der Vorschlags-Leseregel (par.5b) NEGATIV.
- **Einschraenkung:** alle 20 Entscheide aus EINER Datei (10 Partien), Runde 1 einmal
  vertreten. Als Antwort auf die Frage von par.5b nicht tragfaehig; als Pilot fuer Mechanik und
  Kosten ausreichend: alle Fortsetzungen ab Mitte-Tiling-Zustaenden enden regulaer.
- **Kosten:** 2.352 s Wanduhr, 15.974 s CPU, 10 Threads, 4,67 s je Partie (504 Partien).
- **Nebenlast:** ein pre-commit-Hook einer Parallelsitzung (56 s, 651 Tests) lief neben den
  Zeilen 8-10 von `playouts.jsonl`. Nachgespielt mit denselben Seeds: alle drei Ergebnisse
  identisch; nur deren `wall_s` ist gebremst.
- **Werkzeugfix waehrend des Laufs:** `net_self_play_games` haengt einen Diagnose-Eintrag ohne
  `game_id` an; `game_outcomes` ueberspringt ihn jetzt (erster Start brach daran ab).

**Folge (Nutzer-Entscheid 2026-11-23):** *"TV brauchen wir nicht grossartig besprechen. Das muss
das netz einfach lernen."* Kein Hauptlauf, kein eigener Bau fuer Seitenarm T. Das Tiling lernt
die Entity-Linie ueber PPO (`PREREG_ppo_entity_training.md` par.4, Mass in P1 par.5).

## Nachtrag 2026-12-17 (Audit Prereg gegen Code)

tract 0.23 ist gemergt: `engine/Cargo.toml` fuehrt `tract-onnx = "=0.23.10"` (Entscheid und Merge 2026-11-30, `PREREG_entity_search_generations.md` par.5, par.10.11). Die Aussagen "tract 0.23 nur auf Branch" und "auf main (tract 0.21)" (par.7b Folge, par.9) sind damit ueberholt.

## Rueckbau 2026-12-28

Entfernt: der Python-Zwilling des Merkmalsbauers samt `engine/examples/planes_parity.rs` (Merkmale kommen nur
noch aus Rust, `MOSAIC_FEATURES_FROM_RUST` nur noch leer oder `1`) und der E4-Block (`supply_demand`). Die
Planes-Paritaetspruefung Python gegen Rust ist damit nicht mehr fahrbar.
