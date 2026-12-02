<!-- STATUS: OFFEN | Frage: Aus welchem Fenster (Erzeuger, Klassen, Mengen, Altbestand, Validierung) wird die zweite Generation der Entity-Linie trainiert, und welche Record-Felder muessen vor der Erzeugung im Wheel sein? | Beleg: Mengen entschieden, 26.000 Partien mit Wertziel (6.000 Sockel, 20.000 Schwarm aus Erzeuger, Tessa, v34), voll erzeugt, Verdopplungskurve als Messung (par.4); RAM begrenzt nicht (par.8 Nr. 2); Tessa-Schwarm @400 nach der Sims-Vorstufe (par.4b); offen par.8 Nr. 1; Voraussetzungen Vorstufe Sims (PREREG_entity_search_generations.md par.6b) und Ast M (par.4j, M3). -->
# Fenster der zweiten Generation (g2) der Entity-Linie

## par.1 Auftrag

Nutzer 2026-12-01: *"waehrenddessen kannst schon ueberlegen welches fenster wir fuer das self play
erstellen, gerne als prereg"*. Haupt-Prereg der Linie: `PREREG_entity_search_generations.md`.

## par.2 Ausgangslage (geprueft bzw. gelesen 2026-12-01)

- **g1-Fenster** (`data/window_entity_g1_k12.txt`, Haupt-Prereg par.6 und par.10.5): 2.000 Dateien,
  1.600 korrigierte v34-b01-Dateien aus dem b09-Fenster (@400) plus 400 Dateien Tessa-Korpus
  (`selfplay_v35-b16-policy-s400`), alle Policy-Traeger; Trainingsanteil 1.850 Dateien mit
  3.609.480 Zustaenden, Val 150 Tessa-Dateien (Haupt-Prereg par.10.9). Kaltstart, Brier-Minimum in
  Epoche 1.
- **DAgger-Korpus** (Haupt-Prereg par.10.17): 2.000 Partien g1 @400, Policy-Ziel und `root_q` von
  Tessa @400, Wertziel Ausgang der g1-Partie; als alleiniger Afterburner-Korpus ohne Wirkung
  (123:127), Wertkopf lernte die Ausgaenge auswendig.
- **Brier je Runde** (Haupt-Prereg par.10.16): g1 liegt in jeder Runde hinter Tessa, der Abstand
  waechst bis R5 (+0,0157); lambda-Profil E (frueh Ausgang, spaet Suchwert) ist auf dem WDL-Kopf im
  Brier besser (par.4e), fuer Ast M nicht uebernommen (par.4j).
- **Warmstart gegen Kaltstart** (Auswertung aller 84 Trainings-Manifeste, Haupt-Prereg par.10.17):
  Kaltstarts haben das Brier-Minimum 19 von 20 Mal in Epoche 1, Warmstarts meist in Epoche 2-7;
  Tessas Wertkopf ist ueber viele Warmstart-Generationen gewachsen.
- **Projektlehren** (Projektgedaechtnis, in dieser Sitzung nicht neu gemessen): Zwei-Klassen-Fenster
  (Policy-Sockel plus wertlastiger Schwarm) seit v20; Policy im Warmstart-Regime frueh gesaettigt,
  Wertkopf datenhungrig; in der v33-Aera war Volumen KEIN Hebel mehr (`PREREG_v33_window.md`
  par.6d); Korpora mit alten Regeln nie wieder ins Fenster; RAM-Grenze rund 5 Mio. Zustaende.

## par.3 Erzeuger und Suche

- **Erzeuger:** das Netz, das nach Ast M feststeht (Ast-M-Netz, wenn es die Uebernahmeregel in M3
  erfuellt, sonst g1). Grund: eine Generation auf einem Kopf, der gleich ersetzt wird, waere
  verschenkt; und die Vorstufe par.6b muss mit demselben Netz laufen.
- **Spec:** Linien-Spec `models/entity_line_tiling_s0.spec.json` (Sims je Knotenart R2 plus Netz-Tiling S0, seit 2026-12-01), der
  Hauptentscheid nach dem Ergebnis von par.6b; Strafleisten-Korrektur und Huelle nach dem Stand von
  Ast H / Ast M (Kruecken der Ast-M-Seite auf 0, sobald gemessen).
- **Streuung wie im DAgger-Rezept** (`models/entity_g1_dagger.recipe.json`): Weg C
  `deviate_prob` 1,0, `tau_argmax_from_move` 1, `start_slot_random_p` 0,15, `tie_mirror_p` 0,5,
  `return_order_random_p` 0,81, `label_rng_split`, eigene Inferenz an.
- **Schwarm wie im v35-Fenster in zwei Unterklassen** (`models/v35_b02.recipe.json`, gelesen
  2026-12-01; Nutzer: *"beim wertschwarm hatten wir ja auch ausfluege und weg c varianten"*):
  `value-deviate` (value-only, Weg C `deviate_prob` 1,0) und `value-excursion` (value-only, Ausflug
  Weg B `excursion_prob` 1,0, KL-Abzweig `excursion_kl_weight` an, `no_root_noise`), dazu
  `excursion_reshuffle`. Im Policy-Sockel Weg C wie oben, keine Ausfluege. Die Wuerfel-Klasse der
  Eroeffnung aus v35 (`policy-dice-v2-r1`) offen, siehe par.8.

## par.4 Klassen und Mengen (Vorschlag, HERLEITUNG)

- **Policy-Klasse (Sockel):** 4.000 Partien mit dem Hauptentscheid aus par.6b; Policy- und
  Wertziele. Kosten: g1 allein 2,96 s je Partie bei 10 Threads und @400 (Haupt-Prereg par.10.15),
  also rund 3,3 h (Hochrechnung; mit 565 Sims am Hauptentscheid eher mehr).
- **Wert-Schwarm (nur wenn par.6b ihn traegt):** 4.000-8.000 Partien mit kleinerem Hauptentscheid,
  Policy maskiert, nur Wertziele (Ausgang bzw. Rest-Margin bei Ast M; `root_q` nur, wenn die
  Beimischung in M5 traegt). Begruendung: der Wertkopf ist der Engpass (par.10.16, par.10.17).
  Faellt par.6b so aus, dass die Suche erst ab hohen Sims vor dem Netz liegt, entfaellt der
  Schwarm-Anteil von `root_q`, die Ausgaenge bleiben nutzbar.
- **Altbestand:** das g1-Fenster vollstaendig (korrigiert nach K1/K2, gleiche Regeln) als
  Policy-Traeger, weil Tessas und v34-b01s Policy-Ziele noch staerker sind als die des Erzeugers;
  ueber die Generationen wird der Anteil per A/B "Fenster mit gegen ohne aelteste Aera"
  (Val-Brier je Runde, externer Val-Satz) abgebaut.
- **DAgger-Korpus:** als Policy-Traeger mit (Tessa-Ziele auf Stellungen des Schuelers), Wertziele
  aus den g1-Partien; offen, siehe par.8.
- Groesse (HERLEITUNG): 3,6 Mio. (g1-Fenster) + rund 0,75 Mio. (4.000 Partien zu rund 190 Zustaenden)
  + Schwarm; die RAM-Grenze von rund 5 Mio. Zustaenden erzwingt beim Schwarm entweder kleinere
  Mengen oder das Abtrennen eines Teils des Altbestands.

**ENTSCHIEDEN 2026-12-02 (Nutzer), ersetzt die Mengen oben:** *"6000 sockel spiele -> 2000 tessa und 4000 g1,
20000 schwarm spiele -> 8000 g1, 8000 tessa, 4000 v34. dann bekommt der value head 26k spiele"*, dazu *"du kannst
die self plays so oder so machen. dann haben wir bereits puffer fuer die verdopplungskurven"*.

| Quelle | Sockel (Policy + Wert) | Schwarm (nur Wert) | Bestand nutzbar | neu zu erzeugen |
| --- | --- | --- | --- | --- |
| Erzeuger der Generation ("g1" im Wortlaut) | 4.000 | 8.000 | 0 | 12.000 |
| Tessa (v35-b16) | 2.000 | 8.000 | 2.500 (250 Trainingsdateien; die 1.500 Val-Partien bleiben draussen) | rund 7.500 |
| v34-b01 | - | 4.000 | 16.000 (davon Schwarm deviate/excursion 8.000) | 0 |

Bestand gezaehlt 2026-12-02 aus `data/window_entity_g1_k12_{train,val}.txt` (Dateien je Klasse, 10 Partien je
Datei). Groesse (HERLEITUNG): 26.000 Partien zu rund 195 Zustaenden (g1-Fenster: 3.609.480 / 18.500) = rund
5,1 Mio. Zustaende, mit duennen Policy-Zielen rund 2,37 KB je Zustand = rund 12 GB; Spitzenbedarf von train.py
nicht gemessen. **Die Mengen werden voll erzeugt**; die Verdopplungskurve (par.7b) laeuft auf Teilmengen davon
als MESSUNG mit (Puffer), nicht als Stopp-Regel der Erzeugung. **Offen, Lesart des Koordinators (nicht vom Nutzer
bestaetigt):** (1) "g1" = der Erzeuger dieser Generation, also der M3-Kandidat `entity-marginlam03a1`, falls M3
besteht; (2) die 4.000 v34-Partien kommen aus den bestehenden Schwarm-Klassen deviate/excursion (je 2.000); die
v34-Policy-Klassen fallen damit aus dem Fenster; (3) die neuen Tessa-Partien werden mit dem korrigierten Motor
(K1-K12) und der Tessa-Spec erzeugt; ihre Erzeugung haengt nicht an M3 und kann davor laufen.

## par.4b Sims der Tessa-Erzeugung (registriert 2026-12-02, VOR dem Lauf; Nutzer: *"ja bereit sie vor. muessen nur
vorher checken welche sim anzahl sinn macht"*)

**Frage:** mit wie vielen Sims spielt der Tessa-Schwarm (8.000 Partien, nur Wertziele)? Der Sockel bleibt beim Bestand
@400 (`v35-b16-policy-s400`, 2.500 Trainingspartien decken die 2.000). Warum die Frage traegt: das Wertziel der Linie
mischt den Wurzelwert der Erzeugersuche bei (lambda 0,3, Wertziel par.10.35); ist die Suche beim Wert schlechter als
das rohe Netz, lernt der Kopf Rauschen. Praezedenz `PREREG_v35_window.md` par.11d (Erzeuger v34-b01, 2D): @100 war die
Suche in R1 signifikant SCHLECHTER als das Netz und in R2/R3 nicht besser, @400 ab R2 klar vorn, R1 auch @400 nicht
signifikant (-0,0002).

**Lauf:** `models/entity_g2_tessa.recipe.json`, Klassen `sims-probe-s100/-s200/-s400`: Einstellung des Schwarms
value-deviate (value_only, Weg C, deviate_prob 1,0), Erzeuger Tessa mit der Erzeugungs-Spec des Tessa-Korpus
(`models/v35_generation.spec.json`), je 200 Partien (20 Dateien), gleiche Seeds 20268100, aktuelles Wheel (K1-K12),
Ausgabe `data/probe_tessa_sims/`, Kette `tools/chains/entity_g2_tessa_sims_probe.ps1`. Auswertung
`tools/checkpoint_val_eval.py` Block `root_q_compare` mit dem rohen Netz `alphazero_v35-b16_brierbest.pth` (Manifest
`models/manifest_train_v35-b16_20261009_041044.json`), je Stufe als Klasse; Artefakt
`evaluations/artifacts/tessa_sims_probe_rootq.json`.

**Messgroesse:** je Stufe und Runde 1-4 diff = Brier(rohes Netz) minus Brier((root_q+1)/2) auf identischen Zustaenden,
positiv = Suche besser; Grundmenge die Zustaende der Stufe mit root_q_mask > 0 und bekanntem Ausgang; Einheit Brier je
Zustand; CI Datei-Bootstrap (20 Dateien je Stufe). Mitberichtet: Runde 5, Kosten je Partie je Stufe (Manifest).

**Regel (vor dem Lauf):** gewaehlt wird die KLEINSTE Stufe, bei der R2, R3 und R4 je signifikant positiv sind und R1
nicht signifikant negativ. Abweichung von der Regel der Stammdatei par.6b (dort alle Runden 1-4 positiv), weil nach
der Praezedenz auch @400 in R1 nicht signifikant vorn lag und die strenge Fassung keine Stufe waehlen wuerde. Erfuellt
keine Stufe die Regel: @400 (Praezedenz v35-b02). Liegt die gewaehlte Stufe unter 400, folgt vor der Massen-Erzeugung
die Staerkepruefung par.7d Punkt 1 (kleine gepaarte Arena Schwarm-Stufe gegen @400, gleiches Netz; Start nur mit dem
Nutzer).

**Ergebnis (2026-12-02, Koordinator):** 3 x 200 Partien, je Stufe 20 Dateien, Wanduhr 421,6 / 614,3 / 977,7 s, also
2,11 / 3,07 / 4,89 s je Partie @100 / @200 / @400 (10 Threads, Maschine sonst frei; Lauf-Manifeste in
`data/probe_tessa_sims/`). Auswertung `tessa_sims_probe_rootq.json` (200,9 s; Exit 3 = Selbstpruefung FAIL, erwartet:
anderer Val-Satz als im Training, Policy-Breite 414 gegen 415; das Netz laedt vollstaendig, 7 ueberzaehlige
Schluessel = stillgelegte Koepfe). Grundmenge je Stufe die Zustaende mit root_q_mask > 0 und bekanntem Ausgang,
Einheit Brier je Zustand, diff = Netz minus Suche (positiv = Suche besser), CI Datei-Bootstrap ueber 20 Dateien:

| Stufe | R1 | R2 | R3 | R4 | R5 (Bericht) |
| --- | --- | --- | --- | --- | --- |
| @100 (n 6.233 / 6.535 / 6.291 / 5.756 / 4.105) | +0,0038 [-0,0054; +0,0115] | +0,0080 [-0,0020; +0,0156] | **+0,0133** [+0,0059; +0,0198] | **+0,0130** [+0,0074; +0,0188] | +0,0183 |
| @200 (n 6.154 / 6.521 / 6.278 / 5.687 / 4.149) | +0,0014 [-0,0062; +0,0079] | +0,0044 [-0,0043; +0,0127] | **+0,0124** [+0,0059; +0,0181] | **+0,0140** [+0,0088; +0,0194] | +0,0180 |
| @400 (n 6.217 / 6.448 / 6.244 / 5.655 / 4.128) | -0,0029 [-0,0100; +0,0032] | +0,0022 [-0,0060; +0,0102] | +0,0046 [-0,0011; +0,0106] | **+0,0164** [+0,0110; +0,0219] | +0,0280 |

- **Nach der Regel erfuellt keine Stufe** (R2 nirgends signifikant positiv) -> **@400** (Praezedenz v35-b02).
- Mitzulesen: die Praezedenz wiederholt sich fuer Tessa NICHT. @100 ist die Suche in R1 nicht schlechter als das Netz
  (v34-b01 damals -0,0103 signifikant), und R3 ist @100/@200 signifikant vorn, @400 nicht. Die Stufen sind aber NICHT
  gepaart: jede Stufe bewertet ihre eigenen Stellungen, und die @400-Partien haben schwerere (das rohe Netz liegt dort
  in R4 bei 0,185 gegen 0,163 @100). Mit 20 Dateien je Stufe ist die Aufloesung gering (CI-Breite rund 0,015 in R2).
  Der Befund spricht nicht gegen kleinere Sims beim Wert, belegt sie aber auch nicht; die Staerkepruefung par.7d
  (spielt der Schwarm schwaecher?) ist dafuer nicht gelaufen.

## par.5 Training

Warmstart vom Erzeuger (nicht kalt; Grund par.2), Rezept wie g1 bis auf den Kopf (Ast M) und die
Epochenzahl; Auswahl nach Brier, zusaetzlich Epochen-Checkpoints (`--save-epoch-models`).

## par.6 Validierung

- **Fester externer Val-Satz** fuer den Vergleich ueber Generationen: die 150 Tessa-Val-Dateien des
  g1-Fensters (`data/window_entity_g1_k12_val.txt`), Brier je Runde gegen den reinen Ausgang
  (`tools/checkpoint_val_eval.py`, Block `round_brier`). Bleibt in allen Generationen gleich.
- **Val-Split der neuen Partien** (nach Partien getrennt) fuer die Epochenwahl.
- Zusaetzlich die Trennung "Datenmangel gegen Verteilungsverschiebung" aus Haupt-Prereg par.6b
  (zurueckgehaltene v34-b01-Dateien).

## par.7 Record-Felder VOR der Erzeugung (Projektlehre: ein Feld, das erst nach dem Start ins Wheel kommt, fehlt der ganzen Generation)

- **Zweiter Wurzelwert P(Sieg)**, falls die Suche mit V2 = E[u] spielt (Haupt-Prereg par.4j: dann ist
  `root_q` keine Siegwahrscheinlichkeit).
- **Tiling-Records fuer Netz-Tiling S1-S3** (Haupt-Prereg par.4i): heute traegt die Tiling-ID kein
  `space_index` und der Record nennt nur die Chip-Reihe, nicht die verbrauchten Chips; damit g2
  schon Lernmaterial fuer S1 liefert, muessen Zelle (Reihe, Slot, Feld) und Chip-Allokation (nach
  Farbsignatur) additiv in den Record.
- **F3, schwebende Wahl an Zwischenknoten** (Haupt-Prereg, K5-Befund F3; ENTSCHIEDEN, Nutzer 2026-12-01: *"ja, F3 vor g2 einbauen"*): Zustandsfelder der offenen Teilstufe (Platte und Slot vor der Rotation, offene Rueckgabe-Menge, offene Mondsteine samt bisheriger Reihenfolge) additiv in den Record, ohne Leck verdeckter Information; die neue Eingabebreite (Block aus `pending_stage.rs`) ist eine spaetere Netz-Aenderung.
- **Zaehler der Sims je Knotenart** im Self-Play-Einstieg (heute nur in der Arena verdrahtet,
  Haupt-Prereg par.10.20).
- Pruefung vor dem Start: je Feld einen Record des Probelaufs oeffnen und das Feld suchen.
- Teil e (Nutzer 2026-12-01: *"die ausgegebenen chips sollten nicht aus der hand verschwinden"*):
  ausgegebene Chips je Spieler als Gedaechtnis und die noch verdeckten Chips je Art.

**GEBAUT (2026-12-01, Commits `735639bd` Strafleisten-Feld, `3d3e0fcf` Record-Felder; Eintrag
Haupt-Prereg par.10.23):** additive Felder `tiling_choice` (Waehler s0/solver, S0-Zaehler,
verbrauchte Chips mit Farbsignatur und Art; die volle Zielzelle mit `space_index` stand schon in
`policy[0].action`), `root_win_p` (Besuchsmittel der unkorrigierten Blatt-P(Sieg), Umstellpunkt fuer
V2 `net_mcts.rs` `leaf_win_prob`), `search_sims` (Knotenart, Budget, gelaufen), im Zustand
`pending_stage` (F3) und `hidden_bonus_chip_kinds`, je Spieler `spent_bonus_chips`. Probelauf 20
Partien g1 mit Linien-Spec (`data/g2_fields_probe_20261201/`): Zugverlauf und alle Bestandsfelder
bytegleich zum vorigen Wheel, jedes Feld belegt (4.112 Records, Chip-Bilanz 20 in jedem Record).
Netzeingang und NUM_ACTIONS unveraendert.

## par.7b Dosispruefung: reichen die Partien? (Nutzer 2026-12-01: *"wie genau ueberpruefst du ob die partieanzahl ausreichend ist fuers self play bzw. fuers training?"*)

Gemessen, nicht geschaetzt, und zwar WAEHREND der Erzeugung (GPU-Training darf neben dem
CPU-Self-Play laufen, CLAUDE.md):
1. **Verdopplungskurve:** die Erzeugung schreibt Dateien in Bloecken; nach 1.000, 2.000, 4.000
   (ggf. 8.000) neuen Partien je ein Warmstart-Training nach dem g2-Rezept, 2 Epochen, 2 Seeds, mit
   demselben Altbestand. Gemessen auf dem festen Val-Satz (par.6): Brier je Runde gegen den reinen
   Ausgang und Policy-Val, gepaarte Differenz zwischen benachbarten Stufen mit Datei-Bootstrap.
2. **Regel:** weiter erzeugen, solange die letzte Verdopplung in mindestens einer der Runden 3-5
   eine Brier-Verbesserung mit CI ohne 0 bringt; stoppen, wenn zwei Verdopplungen hintereinander
   nichts Signifikantes bringen. Policy und Wert getrennt lesen (Projektlehre: Policy saettigt frueh,
   der Wertkopf ist hungrig), damit eine eventuelle Schwarm-Klasse (nur Wert) gezielt verlaengert
   wird.
3. **Ueberanpassungs-Signal je Stufe:** Epoche des Brier-Minimums und Abstand Train- zu Val-Verlust.
   Liegt das Minimum in Epoche 1 und steigt der Val-Brier danach steil (Muster Afterburner, par.10.17
   der Haupt-Prereg), ist der Korpus fuer den Kopf zu klein.
4. **Zwei Val-Saetze** (Haupt-Prereg par.6b): beide schlechter = Datenmangel (mehr Partien), nur der
   Tessa-Satz schlechter = Verteilungsverschiebung (anderer Lehrer bzw. Altbestand).
5. **Abschluss:** eine Arena "Training auf voller gegen halbe Menge" nur, wenn die Offline-Kurve
   knapp ist (Praezedenz: Korpus-Dosis 2026-08, voll gegen halb 479:321, `PREREG_corpus_dose.md`
   laut Projektgedaechtnis).
Kosten (HERLEITUNG): je Stufe 2 Laeufe zu rund 10-15 min GPU plus Auswertung, parallel zur Erzeugung.

## par.7c Sims und Partien je Klasse (Nutzer 2026-12-01: *"fuer mich stellen sich immer zwei fragen: welche sim anzahl und wieviel partien"*, dann *"nimm das so ins g2-fenster auf"*)

Beide haengen ueber die Rechenzeit zusammen (Kosten rund Partien x Sims). Aufteilung nach Kopf
(HERLEITUNG, gestuetzt auf die Projektlehren in par.2): die Policy braucht Sims (ihr Ziel ist die
Suchverteilung), aber wenige Partien; der Wert braucht Partien (sein Ziel ist der Ausgang bzw. die
Rest-Margin), aber kaum Sims.

| Klasse | Sims | Partien |
| --- | --- | --- |
| Policy-Sockel | Hauptentscheid aus Haupt-Prereg par.6b (kleinste Zahl, bei der die Suche in R1-R4 klar vor dem Netz liegt) | bis die Policy-Kurve der Dosispruefung (par.7b) satt ist |
| Wert-Schwarm | so wenig wie moeglich, solange die Partien sinnvoll gespielt sind (par.7d) | bis die Brier-Kurve der Dosispruefung satt ist |

## par.7d Werden die Schwarm-Partien sinnvoll gespielt? (Nutzer 2026-12-01: *"wie ueberpruefst ob die partien sinnvoll gespielt werden?"*)

Das Risiko ist nicht nur Rauschen: der Wertkopf lernt den erwarteten Ausgang UNTER DER POLITIK, die
die Partie zu Ende spielt. Spielt der Schwarm schwaecher als der Erzeuger, lernt der Kopf den Wert
einer Stellung fuer einen schwaecheren Spieler (verzerrtes Ziel). Pruefung je Kandidaten-Sims-Zahl
des Schwarms, vor der Massen-Erzeugung:
1. **Staerkeabstand:** kleine gepaarte Arena Schwarm-Einstellung gegen Erzeuger-Einstellung (gleiches
   Netz), z.B. 100 Partien, Margin je Partie auf Block-Ebene. Schwelle vor dem Lauf festlegen
   (Vorschlag: Margin-Abstand hoechstens rund 3 Punkte je Partie, Groessenordnung von Ast R).
2. **Zugqualitaet:** eine Stichprobe von rund 500 Schwarm-Entscheiden mit der Erzeuger-Suche neu
   suchen: Anteil der Schwarm-Zuege, die dort unter den Top-3 liegen, und Wertverlust (Q des
   gewaehlten Kinds minus Q des besten) in Siegwahrscheinlichkeit; je Runde und Knotenart.
3. **Stellungsverteilung:** die sechs Standard-Kennzahlen, Partielaenge, Haeufigkeit der Knotenarten
   je Runde des Schwarms gegen die Policy-Klasse; grosse Abweichungen heissen, der Schwarm erzeugt
   Stellungen, die der Erzeuger nie erreicht.
4. **Wirkung auf den Wert:** im Rahmen der Dosispruefung (par.7b) ein Training mit gegen ohne
   Schwarm, gemessen auf dem Val-Split der POLICY-Klasse und dem festen Tessa-Val-Satz: hilft der
   Schwarm dort nicht oder schadet, ist er zu schwach oder zu verschoben.
Gewaehlt wird die kleinste Schwarm-Sims-Zahl, die 1 und 2 besteht; 3 und 4 entscheiden, ob der
Schwarm ueberhaupt ins Fenster kommt.

**Abgrenzung zu Weg C und Ausfluegen:** beide verschieben die Stellungsverteilung ABSICHTLICH (ein
oder wenige Zuege abseits der eigenen Politik, danach spielt der Erzeuger-Einstellung weiter); das
ist gewollte Abdeckung, kein Fehler. Punkt 3 wird deshalb getrennt gelesen: (a) Stellungen VOR dem
Abzweig gegen die Policy-Klasse (muessen gleich verteilt sein), (b) Stellungen NACH dem Abzweig nur
als Bericht. Die Punkte 1 und 2 pruefen die Spielweise NACH dem Abzweig, denn deren Staerke bestimmt
das Wertziel. Laenge des Ausflugs und Abzweigpunkt wie in v35 (Weg B,
`PREREG_targeted_branching.md` par.7); ob die dortigen Einstellungen fuer das Entity-Netz passen, ist
ungeprueft.

**Ein Ast-Wechsel je Generation (Stammdatei par.9b R3, ENTSCHIEDEN 2026-12-01):** g2 bekommt Ast M, falls M3 besteht; dann wird S1 NICHT mit dem g2-Training trainiert, sondern mit g3 (die Tiling-Record-Felder aus par.7 werden trotzdem vor g2 gebaut, damit g2 das Lernmaterial liefert). Besteht Ast M nicht, bekommt g2 S1.

## par.8 Offene Nutzer-Entscheide

1. DAgger-Korpus ins g2-Fenster (als Policy-Traeger) oder nicht.
2. ~~Altbestand vollstaendig oder sofort teilweise (z.B. nur Tessa-Korpus plus ein Teil v34-b01).~~
   ENTSCHIEDEN (Nutzer 2026-12-02: *"dann musst halt vom speicher her auslagern. das darf nicht unser
   bottleneck sein wenn es dem value head hilft."*): der Arbeitsspeicher entscheidet NICHT ueber die
   Fenstergroesse. Was dem Wertkopf hilft, bestimmen die Dosispruefung (par.7b) und das A/B "mit gegen
   ohne aelteste Aera"; reicht der Speicher dafuer nicht, wird der Ladepfad ausgelagert (Bau, Haupt-Prereg
   par.6c). Damit entfaellt die RAM-Grenze in par.4 als Begrenzung des Schwarms. Gemessen (2026-12-02,
   h5py, Summe der Datensatzgroessen): das g1-Fenster `data/.cache_d4872bcafb95.h5` belegt entpackt
   11,49 GB fuer 3.609.480 Zustaende (3,2 KB je Zustand), davon `states` 6,41 GB (888 x float16) und
   `policies` 3,00 GB (415 x float16, dicht, auch fuer Zeilen ohne Policy-Ziel); Rechner 31,9 GB.
   Der tatsaechliche Spitzenbedarf von train.py ist NICHT gemessen.
   Duenne Policy-Ziele seit 2026-12-02 gebaut (Haupt-Prereg par.6c): `policies` belegt im RAM 0,07 statt 3,00 GB.
3. ~~Mengen der Policy-Klasse und des Schwarms (nach par.6b).~~ ENTSCHIEDEN 2026-12-02, siehe par.4 (26.000 Partien).
4. ~~Ob g2 schon mit Netz-Tiling-Records erzeugt wird.~~ ENTSCHIEDEN (Nutzer 2026-12-01: *"ja,
   felder vor der g2-erzeugung bauen"*): die Tiling-Felder aus par.7 (volle Zelle mit
   `space_index`, verbrauchte Chips nach Farbsignatur, Marker fuer S0-Entscheide) werden vor der
   Erzeugung gebaut und im Probelauf nachgeprueft. g2 spielt das Tiling mit S0 (Linien-Spec), S0 ist
   damit der Lehrer fuer S1 (Haupt-Prereg par.4i), nicht mehr der Loeser. S1 wird mit dem
   g2-Training trainiert (Erweiterung auf rund 467 Aktionen faellt mit den neuen Caches zusammen);
   S2/S3 danach, S4 frueestens eine Generation spaeter und getrennt gemessen.
5. ~~Ob die Eroeffnungs-Wuerfel-Klasse wieder mit hinein soll.~~ ENTSCHIEDEN (Nutzer 2026-12-01:
   *"ja, wuerfelklasse wieder mit rein. die bringt keine echte staerke, soll aber das netz
   vorbereiten dass die erste kuppelplatte halt nicht immer an einer position liegt"*): Klasse
   `policy-dice-v2-r1` wie in `models/v35_b02.recipe.json` (Wuerfel nur Runde 1, Platzwahl eps 0,02,
   Platte aus dem Prior mit T 2, Platzsuche @600; Linien-Spec statt Tessa-Spec), Wertmaske der
   Wuerfelphase im Training (`MOSAIC_MASK_DICE_PHASE_VALUE`, steht schon im g1-Rezept). Zweck
   Abdeckung, nicht Staerke; deshalb kein eigenes Tor, nur Bericht der sechs Kennzahlen.

## par.9 Entscheidungsmetrik der Generation

Wie Haupt-Prereg par.7: Tor gegen den Erzeuger @400 (gepaart, Blockgroesse 5, SPRT), Fortschrittsmarke
gegen die ehrliche Live-Tessa mit ihrer eigenen Spec; dazu Brier je Runde auf dem festen Val-Satz und
die sechs Standard-Kennzahlen.
