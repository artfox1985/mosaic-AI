<!-- STATUS: ENTSCHIEDEN | Frage: Wie viel der Ergebnisvarianz einer Partie erklaert das Glueck an den vier Rundenuebergaengen, und reicht das fuer glueckbereinigte Value-Ziele? | Beleg: STOP nach par.6: R2_z = -0,017 (95 % -0,026..-0,008, n = 5.000 Partien), alle drei Gegenproben gruen; das vom Netz gesehene Uebergangsglueck ist klein und ueberwiegend Schaetzrauschen (OLS-beta 0,17, par.8). Hebel A in dieser Form erledigt (par.8). -->

# Vorregistrierung: glueckbereinigte Value-Ziele (Luck Adjustment, Stufe 1: Varianz-Sonde)

**Angelegt 2026-11-21, VOR jedem Bau und jeder Messung.** Nach dem Projektabschluss
(Tessa = v35-b16, 2026-10-09) als Frage nach weiteren Hebeln. Nutzer 2026-11-21:
*"ich bin vom self play des selben modell gegeneinander nur minder ueberzeugt ... aber ich denk
das wird zum teil ueber den zufallsfaktor des spiels an sich geschluckt"*, auf die Machbarkeitspruefung
*"ja, pruef die Machbarkeit fuer A"*, dann *"Ja, Prereg anlegen"*.

## par.1 WARUM

Ein Partieausgang ist das Ziel fuer rund 200 Entscheidungs-Records (geprueft an einer Partie aus
`data/selfplay_v34-b01-policy-s400_*`: 34-36 Drafting- und 5-11 Tiling-Records je Runde). Ein
grosser Teil seiner Streuung kommt aus Zufall, den kein Zug beeinflusst hat. Das Value-Ziel ist
damit verrauscht, und das Rauschen kuerzt sich nur ueber sehr viele Partien heraus.

**Idee (Kontrollvariate, aus Backgammon-Luck-Adjustment und AIVAT bekannt):** an jeder
Zufallsstelle c mit Vorzustand s wird gemessen, wie viel besser oder schlechter die echte Ziehung
war als der Erwartungswert ueber alle Ziehungen:

    luck_c = V(s nach echter Ziehung) - Mittel_k V(s nach Stichprobe k)

und das Ziel wird zu z' = z - Summe_c luck_c (Perspektive Spieler 0, Einheit wie z).

**Warum das ohne Verzerrung geht (HERLEITUNG, Standardargument, hier nicht gemessen):** die echte
Ziehung und die K Stichproben stammen aus derselben bedingten Verteilung, also ist jeder
Glueckterm im Mittel null, und zwar fuer JEDES V. Ein schlechtes Netz kostet nur Wirkung
(weniger Varianzsenkung), es verschiebt das Ziel nicht. Voraussetzung: die Stichproben ziehen
aus der Informationsmenge, die beide Spieler haben (par.3). Genau diese Voraussetzung prueft
die Gegenprobe par.5 (b).

**Gegenargument, ausdruecklich:** mehr Volumen ist seit v33 kein Hebel mehr (Memory
"Corpus dose"; nicht in dieser Sitzung nachgemessen). Eine Varianzsenkung um R2 wirkt wie
ein effektiver Volumenfaktor 1/(1-R2). Wenn Volumen nicht hilft, hilft auch das nicht, ausser
das Rauschen schadet je Record auf anderem Weg als nur ueber die Partienzahl. Deshalb liegt die
GO-Schwelle in par.6 hoch.

## par.2 ZUFALLSSTELLEN DER ENGINE (geprueft 2026-11-21)

| Stelle | Ort | Stufe 1 |
|---|---|---|
| Fabrik-Neubefuellung aus Beutel/Turm, neue Bonuschips | `engine/src/state.rs:604` `setup_new_round`, 4-mal je Partie (Runde 1->2 bis 4->5) | **gemessen** |
| Ziehen vom Kuppelstapel | `engine/src/game.rs:182 ff.` (`pending_stack_draw`) | nicht abgedeckt |
| Aufdecken eines Bonuschips | `engine/src/factory.rs:13` (`bonus_chip_revealed`) | nicht abgedeckt |
| Spielaufbau | `engine/src/state.rs:532` `setup_new_game` | entfaellt (steckt im Wert der Startstellung) |

Der Chip liegt schon bei der Befuellung fest, wird aber erst spaeter aufgedeckt. Fuer die
Spieler ist das Aufdecken eine eigene Zufallsstelle; Stufe 1 rechnet sie dem Rundenuebergang
NICHT zu (der Wert direkt nach der Befuellung kennt den verdeckten Chip nicht).

## par.3 VORHANDENE BAUSTEINE (geprueft 2026-11-21)

- `engine/src/round_transition.rs:137` `resolve_to_pre_chance`: spult eine Tiling-Stellung
  deterministisch (exakter DFS-Tiling-Solver, dieselbe Politik wie Self-Play) bis vor den letzten
  `EndTiling` vor. Prueft nur `Phase::Tiling`, NICHT die Runde.
- `engine/src/round_transition.rs:205` `advance_one_chance`: mischt Beutel und Bonuschip-Pool
  neu und wendet den letzten `EndTiling` an (Turm-Nachfuellung laeuft natuerlich mit).
- `engine/src/round_transition_resample.rs:81` `autoplay_to_round5_and_resample` plus PyO3-Huelle
  `autoplay_to_round5_and_resample_json` (`engine/src/lib.rs:2417`): verbindet beides, ist aber
  hart auf `round == 4` begrenzt (`round_transition_resample.rs:86`).
- `tools/r4_value_calibration.py:236` `measure_one_state`: bewertet K Neubefuellungen und die echte
  Folgestellung und prueft per Anker, dass der Vorlauf zum echten ersten Runde-5-Record passt
  (`dome_grids_equal`). Rechnerisch ist das schon luck_c fuer 4->5, damals fuer die Kalibrierung
  gebaut (`PREREG_r4_value_calibration.md`).
- Netzwert ohne Suche: `tools/r5_value_calibration.py` `load_torch_model`,
  `raw_value_points_torch`, `value_to_win_prob` (`(v+1)/2`), `points_to_pts` (`50*atanh(p)`).
- Records: gzip-Pickle, Liste je Entscheidung, Feld `state` = MASKIERTE Sicht (`bag_colors`,
  `tower_colors`, keine verdeckten Reihenfolgen); `json_to_state` mischt das Verdeckte neu.
  Fuer die Befuellung ist das die richtige Bedingung: die Beutelreihenfolge kennt keiner der
  beiden Spieler. Lader: `corpus_io.py:47` `load_records`.

## par.4 STUFE 1: VARIANZ-SONDE (kein Training)

**Grundmenge:** Partien aus `data/selfplay_v34-b01-policy-s400_*` (100 Dateien) und
`data/selfplay_v34-b01-policy-s400-vol_*` (400 Dateien), nur `completed`. `tie_mirrored` bleibt
DRIN: das Feld ist die Muenze des Spiegelknopfs je Partie (`engine/src/knob_registry.rs:183`,
`MOSAIC_TIE_MIRROR_P`), keine Duplikat-Markierung (Korrektur vor dem Bau, 2026-11-21; der erste
Entwurf schloss diese Records faelschlich aus). Die Klassen `value-deviate`, `value-excursion` und `dice`
bleiben draussen (verzweigte oder erzwungene Partien). Partien je Datei: an den ersten drei
Dateien gezaehlt 10 (30 Partien, 5.962 Records); die Gesamtzahl wird im Artefakt gezaehlt,
nicht hochgerechnet.

**Bewertungsnetz:** `models/alphazero_v35-b16_brierbest.pth` (Tessa), roher Value- und Punktekopf,
keine Suche.

**Je Partie und Uebergang r -> r+1 (r = 1..4):**

1. Vorzustand: letzter Record der Runde r mit `phase == "tiling"`, dann `resolve_to_pre_chance`.
2. K = 32 Neubefuellungen ueber `advance_one_chance`, Seed stellungsgebunden
   (`seed + 1000 * partie_index + 100 * r + k`).
3. Echte Folgestellung: erster Record der Runde r+1.
4. luck_r = V(echt) - Mittel_k V(Stichprobe k), auf Spieler 0 gemappt; dasselbe fuer den
   Punktekopf in Punkten (`points_to_pts`).

**Bau dafuer (Plan, nichts davon existiert):**

- Rust: `autoplay_to_next_round_and_resample(state, n_samples, seed)` fuer Runde 1..4, englische
  Bezeichner; der Bestand `autoplay_to_round5_and_resample` wird ein Wrapper darauf
  (Verhalten fuer Runde 4 byte-gleich, eigener Test). Neue PyO3-Huelle. Danach Wheel-Neubau und
  `/mosaic-anchor-invariance` (reine Ergaenzung, die Regel gilt trotzdem).
- Python: `tools/probes/luck_variance_probe.py`, Bausteine aus par.3 importiert, Fortschritt je
  50 Partien mit `flush=True`, `laufzeit`-Block im Artefakt, Artefakt
  `evaluations/artifacts/luck_variance_probe.json`.

## par.5 KENNZAHLEN UND GEGENPROBEN

**Tragende Kennzahl:** R2_z = 1 - Var(z - L) / Var(z), mit L = Summe_r luck_r.
n = Partien der Grundmenge, Einheit erwartetes Ergebnis aus Sicht Spieler 0 (z in {-1, 0, +1}).
Dazu R2_m fuer die Punktedifferenz (Einheit Punkte). 95-%-Intervall per Bootstrap ueber Partien,
als Robustheit zusaetzlich ueber Dateien (Partien einer Datei teilen einen Chunk-Seed).

**Aufschluesselung:** R2 je Uebergang (luck_r allein) und Streuung von luck_r je Runde.

**Gegenproben (muessen GRUEN sein, sonst ist R2 nicht lesbar):**

- (a) Anker: der Vorlauf passt zum echten Folge-Record (`dome_grids_equal` wie in
  `r4_value_calibration.py`, zusaetzlich: die echten Fabrikinhalte sind als Multimenge aus
  Beutel plus Turm des Vorzustands ziehbar). Quote >= 99 %, sonst Bau-Fehler.
  **Gebaut als** (2026-11-21, `tools/probes/luck_variance_probe.py`): `players` jeder Stichprobe
  gleich `players` des echten Folge-Records, gleiche Seite am Zug. Ausgenommen sind
  `cell_reachable_mask` und `col_f_max`: beide kommen aus `provocation::remaining_colors`, das die
  Farben in den Fabriken zaehlt (`engine/src/provocation.rs:594`, `serialize.rs:256-261`), und
  unterscheiden sich darum je Befuellung rechtmaessig (Smoke-Test: 76 von 80 Uebergaengen nur an
  diesen beiden Feldern abweichend). Die Multimengen-Pruefung der Fabrikinhalte ist NICHT gebaut;
  der `players`-Vergleich deckt den deterministischen Teil (Tiling-Rest, Strafen, Punkte) ab.
- (b) Mittelwert-null: das 95-%-Intervall von Mittel(luck_r) enthaelt 0, je Runde. Wenn nicht,
  ziehen die Stichproben aus einer anderen Verteilung als die echte Befuellung, und die
  Grundannahme aus par.1 ist verletzt.
- (c) Rauschboden: R2 mit K = 32 gegen K = 8 an einer Teilmenge von 200 Partien; weicht es um
  mehr als 0,03 ab, ist K zu klein.

**Standard-Kennzahlen (CLAUDE.md):** Eigene Punkte und Margin stehen je Partie im Artefakt
(`scores`). Reihen-, Spalten-, Strafleistenauslastung und Punkte je Wertungsplatte entfallen
mit Begruendung: die Sonde vergleicht keine zwei Spieler, sondern zerlegt das Ergebnis
derselben Partien; es gibt keinen zweiten Arm, an dem eine Verschiebung sichtbar wuerde.

## par.6 LESEREGEL (vor dem Lauf festgelegt)

Auf R2_z, untere Grenze des 95-%-Intervalls:

- **GO fuer Stufe 2 bei R2_z >= 0,25** (effektiver Volumenfaktor ab 1,33). Stufe 2 ist ein
  Trainings-A/B mit z gegen z' auf demselben Korpus und mehreren Trainings-Seeds (Seed bewegt die
  Metrik 4- bis 6-mal staerker als ein Knopf, Memory "Training seed variance"); sie bekommt einen
  eigenen Absatz VOR ihrem Bau.
- **STOP bei R2_z < 0,10:** das Uebergangsglueck ist zu klein; A in dieser Form ist erledigt.
  Ob das Glueck innerhalb der Runde (Kuppelstapel, Chips) traegt, waere eine neue Frage mit
  eigenem Bau (par.2) und wird hier nicht automatisch angehaengt.
- **Dazwischen: Nutzer-Entscheid**, mit der Aufschluesselung je Runde als Grundlage.

Die Schwellen sind gesetzt, nicht hergeleitet: 0,25 liegt bewusst hoch wegen des
Volumen-Gegenarguments in par.1.

## par.7 KOSTEN

Ungemessen. Je Partie 4 Vorlaeufe und 4 x 33 rohe Netzauswertungen; der Lauf schreibt seine Dauer
in den `laufzeit`-Block. Exklusiv als CPU-Auftrag nach `/mosaic-measurement-run`; Wheel-Neubau
nur, wenn kein Messlauf laeuft.

## par.8 ERGEBNIS

**Lauf 2026-11-21**, `tools/probes/luck_variance_probe.py` mit Default-Argumenten (K = 32,
Seed 20261121, Modell `alphazero_v35-b16_brierbest.pth`, Encoder 2d), Artefakt
`evaluations/artifacts/luck_variance_probe.json`. Grundmenge: 500 Dateien
`selfplay_v34-b01-policy-s400{,-vol}_*.pkl`, n = 5.000 Partien, 20.000 Uebergaenge.
Laufzeit 4.075,8 s Wanduhr, 0,815 s je Partie, threads 6 (laut `laufzeit`-Block).

**Gegenproben (par.5), alle GRUEN:**

- (a) Anker: 20.000 von 20.000 Uebergaengen gruen (Quote 1,0), keine Partie uebersprungen.
- (b) Mittelwert-null: das 95-%-Intervall von Mittel(luck_v) enthaelt 0 in allen vier Runden
  (1->2: -0,0023..0,0022; 2->3: -0,0009..0,0035; 3->4: -0,0014..0,0040; 4->5: -0,0023..0,0009;
  Einheit erwartetes Ergebnis Sicht Spieler 0).
- (c) Rauschboden: n = 200 Partien, R2_z mit K = 32 -0,037, mit K = 8 -0,032; Abstand 0,005
  < 0,03.

**Tragende Kennzahl:** R2_z = -0,0171, 95 % ueber Partien -0,0263..-0,0082, ueber Dateien
-0,0256..-0,0088 (n = 5.000 Partien, Einheit z in {-1, 0, +1}). Untere Grenze unter 0,10:
**STOP nach par.6.** Dazu R2_margin = -0,072 (95 % -0,088..-0,056, Einheit Punkte).

**Aufschluesselung je Uebergang** (n = 5.000 je Zeile): sd(luck_v) 0,081 / 0,082 / 0,097 / 0,057,
R2_z allein -0,003 / -0,004 / -0,006 / -0,004; sd(luck in Punkten) 2,5 / 2,7 / 3,8 / 1,8.

**Lesart (Herleitung, nicht gesondert gemessen):** R2_z = (2 Cov(z, L) - Var L) / Var z. Aus den
sd je Runde folgt Var L etwa 0,026 (unter Unabhaengigkeit der Runden), Var z etwa 1 (Siegquote
0,4996). Waere V an den Zufallsknoten kalibriert, gaelte Cov(z, L) = Var L und R2_z waere etwa
+0,026; gemessen ist Cov(z, L) etwa 0,004. Dazu passt die OLS-Diagnose: beta = 0,17 statt 1,
R2 mit freiem beta 0,0008. Zwei Folgerungen:

1. Selbst wenn alle gemessene Glueck-Streuung echt waere, laege die Obergrenze bei rund +0,03,
   weit unter der STOP-Schwelle 0,10. Nach Folgerung 2 ist das echte Uebergangsglueck eher noch
   kleiner; der Grossteil der Ergebnisvarianz kommt aus dem Spiel selbst (und aus dem Glueck
   innerhalb der Runde, das hier nicht gemessen ist, par.2).
2. beta = 0,17 heisst NICHT, dass V Rundenstarts schlecht bewertet, in dem Sinn, dass dort etwas
   zu holen waere. Rundenstarts sind von Natur aus kaum vorherzusagen, weil das Spiel noch offen
   ist; das zeigt die Korrelation V_p0 mit z, die je Runde von -0,05 auf 0,65 steigt
   (Smoke-Pruefung n = 80 je Runde, Scratch-Pruefung am Smoke-Artefakt, nicht im Baum). Geringe
   Vorhersagekraft allein senkt beta aber nicht, denn beta fragt nach der Kalibrierung der
   Unterschiede, nicht nach der Treffsicherheit. Die naheliegende Lesart (Nutzer-Einwand
   2026-11-21: *"die sind auch nicht sauber zu bewerten. da ist das ganze spiel noch offen"*):
   die Befuellungen unterscheiden sich in Wahrheit kaum, die rund +-0,08 je Uebergang, die V
   ausgibt, sind ueberwiegend Schaetzrauschen des Netzes, und Rauschen in der erklaerenden
   Groesse drueckt einen Regressionsfaktor gegen null (Fehler in den Variablen). Folge fuer
   Hebel B (gezielte tiefe Suche bei Netz-Such-Dissens): Rundenstarts sind KEIN bevorzugtes Ziel,
   denn wo sich die Optionen kaum unterscheiden, bringt eine genauere Bewertung kaum Staerke.
   Nicht gesondert gemessen; wird hier nicht weiterverfolgt.

**Standard-Kennzahlen:** eigene Punkte im Mittel 50,98 (Spieler 0) und 51,18 (Spieler 1),
Margin Sicht Spieler 0 im Mittel -0,20 (sd 20,3), Siegquote Spieler 0 0,4996 (n = 5.000).
Reihen-, Spalten-, Strafleistenauslastung und Punkte je Wertungsplatte entfallen (kein zweiter
Arm, par.5).

**Verdikt:** Hebel A (glueckbereinigte Value-Ziele ueber die Rundenuebergaenge) ist erledigt.
Stufe 2 wird nicht gebaut. Glueck innerhalb der Runde (Kuppelstapel, Chips) bleibt eine
ungestellte Frage (par.6) und wuerde eine eigene Prereg brauchen; nach diesem Befund ist sie
nicht vorrangig.

**Gebaut und bleibt:** `autoplay_to_next_round_and_resample` (Rust, Runden 1-4) mit Wrapper
`autoplay_to_next_round_and_resample_json` und drei Tests; die Sonde selbst.
