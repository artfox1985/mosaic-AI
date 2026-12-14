<!-- STATUS: ENTSCHIEDEN | Frage: Reichen die Partien des g2-Fensters fuer Policy und Wert (Verdopplungskurve, Dosis-Arme g2-b19 bis g2-b22)? | Beleg: GESCHLOSSEN auf Nutzer-Anweisung 2026-12-14; Policy nicht satt und datenhungrig, Leseregel "Maske faellt" erfuellt; Wert offen, Stufe 4.000 nicht ausgeloest, Nutzer-Entscheid bei Bedarf (par.7b, ERGEBNIS 2026-12-03). -->
# Dosispruefung des g2-Fensters (Verdopplungskurve, g2-b19 bis g2-b22)

Ausgelagert am 2026-12-04 aus `PREREG_entity_g2_window.md` par.7b (Nutzer: *"die stammdatei ist viel zu gross"*); der Text ist woertlich verschoben, angepasst sind nur
Ueberschriften und Querverweise. Bezeichnungen wie im Herkunftstext: "Stammdatei" und "Haupt-Prereg" meinen
`PREREG_entity_search_generations.md`; Verweise auf Absaetze, die im Fenster geblieben sind, lauten "g2-Fenster
par.X" (`PREREG_entity_g2_window.md`). Die Absatznummern sind die des Fensters, damit bestehende Verweise gueltig bleiben.

## par.7b Dosispruefung: reichen die Partien? (Nutzer 2026-12-01: *"wie genau ueberpruefst du ob die partieanzahl ausreichend ist fuers self play bzw. fuers training?"*)

Gemessen, nicht geschaetzt, und zwar WAEHREND der Erzeugung (GPU-Training darf neben dem
CPU-Self-Play laufen, CLAUDE.md):
1. **Verdopplungskurve:** die Erzeugung schreibt Dateien in Bloecken; nach 1.000, 2.000, 4.000
   (ggf. 8.000) neuen Partien je ein Warmstart-Training nach dem g2-Rezept, 2 Epochen, 2 Seeds, mit
   demselben Altbestand. Gemessen auf dem festen Val-Satz (g2-Fenster par.6): Brier je Runde gegen den reinen
   Ausgang und Policy-Val, gepaarte Differenz zwischen benachbarten Stufen mit Datei-Bootstrap.
2. **Regel:** weiter erzeugen, solange die letzte Verdopplung in mindestens einer der Runden 3-5
   eine Brier-Verbesserung mit CI ohne 0 bringt; stoppen, wenn zwei Verdopplungen hintereinander
   nichts Signifikantes bringen. Policy und Wert getrennt lesen (Projektlehre: Policy saettigt frueh,
   der Wertkopf ist hungrig), damit eine eventuelle Schwarm-Klasse (nur Wert) gezielt verlaengert
   wird.
3. **Ueberanpassungs-Signal je Stufe:** Epoche des Brier-Minimums und Abstand Train- zu Val-Verlust.
   Liegt das Minimum in Epoche 1 und steigt der Val-Brier danach steil (Muster Afterburner, par.10.17
   der Haupt-Prereg), ist der Korpus fuer den Kopf zu klein.
3b. **Leseregel zur Epoche des Minimums (Nutzer 2026-12-02: *"ja, trag die Leseregel ein"*):** es gibt keine
   Zielepoche. Gelesen wird die RICHTUNG ueber die Verdopplungsstufen: mit mehr Daten muss das Brier-Minimum spaeter
   kommen und der Abstand Train- zu Val-Verlust kleiner werden. Bleibt das Minimum trotz Verdopplung bei Epoche 1-2,
   fehlt nicht Datenmenge, sondern es liegt woanders (geteilter Rumpf; Test "Epochen entkoppeln", Wiedervorlage
   Stammdatei par.6c; gelaufen als g2-b10 / g2-b26, `PREREG_entity_g2_value_head_retrain.md`, Vermerk 2026-12-10). Zur Einordnung (HERLEITUNG, nicht nachgemessen): mit Wert-Stichprobe q 1/4 sieht der
   Wertverlust je Epoche ein Viertel der Zeilen; Minimum in Epoche 2 heisst fuer den Wertkopf rund einen halben
   Durchgang durch die Wertzeilen. Bisher gemessen: Margin-Arme Minimum in Epoche 2 von 4 (Wertziel par.10.35).
4. **Zwei Val-Saetze** (Haupt-Prereg par.6b): beide schlechter = Datenmangel (mehr Partien), nur der
   Tessa-Satz schlechter = Verteilungsverschiebung (anderer Lehrer bzw. Altbestand).
5. **Abschluss:** eine Arena "Training auf voller gegen halbe Menge" nur, wenn die Offline-Kurve
   knapp ist (Praezedenz: Korpus-Dosis 2026-08, voll gegen halb 479:321, `PREREG_corpus_dose.md`
   laut Projektgedaechtnis).
Kosten (HERLEITUNG): je Stufe 2 Laeufe zu rund 10-15 min GPU plus Auswertung, parallel zur Erzeugung.

**Ausfuehrung 2026-12-03 (registriert VOR dem Lauf; Nutzer: *"setz die verdopplungskurve auf und starte"*, Lesart
"Policy-Dosis ueber Schwarm" per Rueckfrage, dann *"selbes spiel dann mit dem value kopf"*).** Die Erzeugung ist
abgeschlossen; die Kurven laufen deshalb als Teilmengen des fertigen g2-Fensters statt waehrend der Erzeugung.
- **Policy-Kurve:** Fenster und Val-Split wie g2-b01; Policy tragen die Sockel (560 Trainingsdateien, 5.600 Partien)
  plus 600 bzw. alle 2.000 Schwarm-Dateien (rund 11.600 / 25.600 Policy-Partien). Stufe 0 = g2-b01 Epoche 2.
  Die oberste Stufe ist "keine Maske" (Nutzer 2026-12-03: *"wuerd mich nicht stoeren wenn wir nicht mehr zwischen
  policy und value unterscheiden muessen"*, dann *"mach pdose2000"*; ersetzt die zuerst registrierte Stufe 1.800,
  bevor sie gerechnet war). Begruendung des Nutzers fuer das Gewicht der Policy: *"die policy ist nochmal
  wichtiger wegen unserem lambda wert im blatt"*. Lesart (HERLEITUNG): bei `value_target_lambda_by_round` 0,3
  stammt der groessere Teil des Wertziels aus dem Suchwert der Wurzel, und den lenkt der Prior; die Policy
  wirkt damit ueber das Ziel auch auf den Wertkopf.
- **Leseregel "Maske faellt":** ist pdose2000 auf dem Tessa-Val-Satz in beiden Seeds bei Policy-Val nicht
  signifikant schlechter als Stufe 0 und beim Brier keiner der Runden 3-5 signifikant schlechter (gepaart,
  Datei-Bootstrap wie unten), entfaellt die Traeger-Maske ab dem naechsten Arm: kein Traeger-Manifest, alle
  Dateien tragen beide Ziele. Wird Policy-Val signifikant schlechter, bleibt die Maske; Vermutung dazu
  (HERLEITUNG, ungeprueft): die Policy-Ziele des Schwarms stammen aus seiner billigeren Wert-Suche.
- **Wert-Kurve:** Traeger-Maske wie g2-b01; Fenster = alle 600 Sockel-Dateien plus 500 bzw. 1.000 Schwarm-Dateien
  (Trainingsteil 1.060 / 1.560 Dateien), volle Stufe 2.000 = g2-b01 Epoche 2. `val_frac` = 40/Fenster, damit
  derselbe Val-Satz von 40 Dateien gezogen wird (Pool und Split-Seed unveraendert; die Kette bricht ab, wenn der
  nachgerechnete Val-Satz abweicht).
- Teilmengen je Schwarm-Klasse anteilig und verschachtelt (`tools/build_dose_curve_g2.py`, Seed 20261203); Rezept
  `models/entity_g2_dose.recipe.json` (g2-b01-Rezept mit 2 Epochen, lr_t_max 12, also dieselbe LR-Kurve wie die
  ersten beiden Epochen von g2-b01; Annahme dabei: Epoche 2 eines 8-Epochen-Laufs gleicht einem 2-Epochen-Lauf bis
  auf GPU-Nichtdeterminismus); je Stufe 2 Seeds; Kette `tools/chains/entity_g2_dose_curve.ps1`, Namen
  `g2-b19`..`g2-b22` mit Modellen `g2-bXXsN_p` (Armtabelle g2-Fenster par.5b). Monolithen aus den vorhandenen Bloecken zusammengefuegt.
- **Epochen der Wert-Stufen (Nutzer 2026-12-03 *"ja, setz das so um"*, vor deren Start):** eine Epoche ist ein voller
  Durchlauf ueber den Trainingsteil (`train.py:2048-2060`, DataLoader ueber den ganzen Datensatz, Schleife `:2644`).
  Bei 2 Epochen bekaemen g2-b21/g2-b22 nur rund 41 % / 61 % der Gradientenschritte der vollen Stufe (Trainingsteil
  1.060 / 1.560 statt 2.560 Dateien; Verhaeltnis ueber Dateien, nicht ueber Zeilen gezaehlt), und "mehr Daten"
  waere mit "mehr Schritte" vermengt. Deshalb **g2-b21 5 Epochen, g2-b22 3 Epochen** (Klassenwert `epochs` im
  Rezept), lr_t_max bleibt 12; verglichen wird je Stufe die **Brier-beste Epoche auf dem g2-Val-Split** (Policy:
  Policy-val-beste Epoche), nicht eine feste Epoche. Rest-Konfund (HERLEITUNG): die spaeten Epochen laufen auf
  kleinerer LR als Epoche 2 der vollen Stufe. Die Policy-Stufen g2-b19/g2-b20 bleiben bei 2 Epochen: gleicher
  Trainingsteil wie g2-b01, also gleiche Schrittzahl.
- **Auswertung (Regel wie Punkt 2, getrennt je Kopf):** fester Tessa-Val-Satz (150 Dateien), Brier je Runde gegen
  den reinen Ausgang und Policy-Val, gepaarte Differenz benachbarter Stufen mit Datei-Bootstrap, je Seed. Ein Kopf
  gilt als *nicht satt*, wenn die letzte Verdopplung in beiden Seeds eine Verbesserung mit KI ohne 0 bringt (Wert: in
  mindestens einer der Runden 3-5; Policy: Policy-Val), als *satt*, wenn keine der beiden Verdopplungen in einem Seed
  signifikant verbessert; sonst offen. Mitberichtet: Epoche des Minimums auf dem g2-Val-Split (bei den Policy-Stufen nur
  1 gegen 2, die Leseregel 3b ist dort nur grob lesbar) und Abstand Train- zu Val-Verlust.
- **Gegenprobe der Policy-Kurve bei gleichem Policy-Signal (Nutzer 2026-12-03: *"Ja, eintragen"*; eingetragen, bevor
  in dieser Datei ein Ergebnis der Policy-Stufen steht).** Die Policy-Stufen haben gleiche Schrittzahl, aber mit der
  Maske waechst auch das Policy-Signal je Epoche (Policy-Partien x Epochen: Stufe 0 5.600 x 2, pdose600 11.600 x 2,
  pdose2000 25.600 x 2). Da der Policy-Fehler bei den Warmstart-Armen bis Epoche 4 weiter fiel (Stammdatei par.6c,
  Verweis Wertziel par.10.35), ist die Policy der Stufe 0 in Epoche 2 nicht austrainiert; eine Verbesserung durch
  pdose kann "mehr Daten" oder "mehr Policy-Updates" sein. Folge: das Urteil *satt* traegt bei 2 Epochen, das Urteil
  *nicht satt* braucht die Gegenprobe. Sie kostet kein Training, weil g2-b01 mit 8 Epochen und lr_t_max 12
  (`models/entity_g2_train.recipe.json`) dieselbe LR-Kurve faehrt und Epochen-Checkpoints schreibt: verglichen wird
  auf dem Tessa-Val-Satz, gepaart mit Datei-Bootstrap je Seed, **pdose600 Epoche 2 (23.200 Policy-Durchgaenge) gegen
  g2-b01 Epoche 4 (22.400)** und **pdose2000 Epoche 2 (51.200) gegen g2-b01 Epoche 8 (44.800, nicht ganz erreicht)**.
  Leseregel: schlaegt pdose sein Gegenstueck in beiden Seeds bei Policy-Val mit KI ohne 0, ist die Policy
  datenhungrig; sonst waren es die Updates, und *nicht satt* gilt nicht als belegt. Restkonfunde (HERLEITUNG): die
  spaeten g2-b01-Epochen laufen auf kleinerer Lernrate (benachteiligt g2-b01); die Policy-Ziele des Schwarms stammen
  aus seiner Wert-Suche (benachteiligt pdose). UNGEPRUEFT: ob der Policy-Verlust unter der Maske ueber die
  Traeger-Zeilen oder ueber den ganzen Batch normiert wird (aendert die Staerke, nicht die Richtung). Nur wenn
  *nicht satt* herauskommt und die Gegenprobe knapp ist: pdose-Stufen auf 4 Epochen verlaengern (Vorschlag, nicht
  entschieden). **GESTRICHEN (Nutzer 2026-12-04): die Gegenprobe ist bestanden, die Bedingung nicht eingetreten.**
  **Nachtrag 2026-12-03 (gemessen, vor jedem pdose-Ergebnis):** auf g2 gilt die Praemisse "Policy faellt bis Epoche
  4" nicht. `g2-b01s1_p` (`manifest_train_g2-b01s1_p_*.json`, `epoch_history`; Grundmenge g2-Val-Split 40 Dateien,
  Einheit Kreuzentropie je Policy-Zeile): Policy-Val 1,3501 / **1,3379** / 1,3419 / 1,3445 / 1,3540 / 1,3676 /
  1,3796 / 1,4008 (Epochen 1-8), Policy-Train faellt durchgehend 1,3714 -> 1,0756. Minimum in Epoche 2, danach
  Schere: nach Punkt 3 das Ueberanpassungs-Signal des Policy-Kopfs bei 5.600 Policy-Partien (ein Seed). Folge fuer
  die Gegenprobe: g2-b01 Epoche 4/8 liegt auf dem g2-Split schlechter als Epoche 2, mehr Updates auf denselben
  Daten helfen hier nicht; die Gegenprobe wird damit voraussichtlich leicht bestanden (HERLEITUNG) und ist auf dem
  Tessa-Satz trotzdem zu rechnen, weil sie dort registriert ist.
  **Seed 2 schwaecht das ab** (`manifest_train_g2-b01s2_p_20261203_125525.json`, zweite Maschine, gleiche Grundmenge
  und Einheit): Policy-Val 1,3493 / 1,3395 / **1,3366** / 1,3391 / 1,3467 / 1,3626 / 1,3765 / 1,3958, Minimum in
  Epoche 3 (0,0029 unter Epoche 2), danach dieselbe Schere. Ueber beide Seeds: Minimum in Epoche 2-3, also frueher
  als "bis Epoche 4", aber in s2 nicht schon in Epoche 2. Der Wert-Brier hat sein Minimum in s1 in Epoche 2
  (0,1833), in s2 in Epoche 1 (0,1837).
- **Volle Stufe der Wert-Kurve (Folge der Regel "Brier-beste Epoche je Stufe"):** g2-b01sN_p in seiner Brier-besten
  Epoche auf dem g2-Val-Split, also s1 Epoche 2, s2 Epoche 1 (dieselben Checkpoints, auf denen A1 gesetzt wurde).
  Die Policy-Kurve vergleicht weiter fest in Epoche 2 (gleiche Schrittzahl), plus Gegenprobe oben.
- **Fortsetzung, falls ein Kopf *nicht satt* ist (Nutzer 2026-12-03: *"trag es in par.7b ein. bis dahin koennen wir
  uns noch ueberlegen welche klasse wir bei bedarf dort hinzufuegen"*):** Puffer gezaehlt 2026-12-03 (Schwarm-
  Dateien `selfplay_*-value-*.pkl` in `data/`, die NICHT in `data/window_entity_g2.txt` stehen, Einheit Dateien zu
  je 10 Partien): ohne v34 nur 404, davon 400 `g1-b58-value-plain` und 4 `g1-b58-value-excursion` (Herkunft der 4
  ungeprueft); v34-b01 dazu 2.000 (sechs Klassen). Die naechste Verdopplung der Wert-Kurve (2.000 -> 4.000 Schwarm-
  Dateien) ist aus dem Puffer ohne v34 also nicht moeglich, eine Zwischenstufe 2.404 waere keine Verdopplung.
  `value-plain` ist zudem das Material von g2-b03/g2-b04 (Armtabelle g2-Fenster par.5b); in der Kurve wuerde es Menge und
  Partieart zugleich aendern. **Offen, Nutzer-Entscheid erst bei Bedarf:** welche Klasse die Stufe 4.000 fuellt
  (neue Erzeugung einer Fensterklasse, v34 oder `value-plain`). Die Policy-Kurve ist davon nicht betroffen, sie
  laeuft nur ueber die Traeger-Maske im vorhandenen Fenster.
- **ERGEBNIS 2026-12-03 (Tessa-Auswertung).** Artefakte `evaluations/artifacts/dose_curve_g2_tessa_eval.json`
  (`tools/checkpoint_val_eval.py`, 15 Checkpoints, Umgebung von g2-b01s1_p ohne `MOSAIC_CARRIER_MANIFEST`, damit alle
  Tessa-Val-Dateien Policy tragen; Laufzeit 208,4 s Wanduhr, 6 Threads, cuda) und
  `dose_curve_g2_tessa_pairs_s1.json` / `_s2.json` (`tools/probes/dose_curve_pairs.py`, 1.000 gepaarte
  Datei-Ziehungen, Seed 20261203). Grundmenge: Tessa-Val-Satz, n = 150 Dateien; Policy 220.061 Policy-Zeilen
  (Einheit Kreuzentropie je Policy-Zeile, gepoolt), Brier R3 65.846 / R4 63.659 / R5 48.803 / alle 302.995 Zustaende
  (Einheit Brier je Zustand gegen den reinen Ausgang). Vorzeichen: Referenz minus Kandidat, positiv = Kandidat besser;
  [KI 95 %].

  | Paar (s1 / s2) | Policy-Val | Brier R3 | Brier R4 | Brier R5 |
  | --- | --- | --- | --- | --- |
  | b01 ep2 -> pdose600 | +0,0338 [+0,0326; +0,0350] / +0,0357 [+0,0345; +0,0369] | +0,0009 ns / +0,0006 ns | 0,0000 ns / +0,0010 ns | -0,0003 ns / +0,0009 [+0,0000; +0,0019] |
  | pdose600 -> pdose2000 | +0,0353 [+0,0344; +0,0363] / +0,0336 [+0,0324; +0,0348] | -0,0002 ns / -0,0005 ns | +0,0006 ns / -0,0002 ns | +0,0013 [+0,0004; +0,0022] / +0,0009 [+0,0001; +0,0017] |
  | b01 ep2 -> pdose2000 (Maske faellt) | +0,0691 [+0,0677; +0,0705] / +0,0693 [+0,0677; +0,0709] | +0,0006 [-0,0009; +0,0021] / +0,0001 [-0,0013; +0,0015] | +0,0006 [-0,0008; +0,0020] / +0,0008 [-0,0006; +0,0023] | +0,0011 [-0,0001; +0,0023] / +0,0019 [+0,0007; +0,0030] |
  | Gegenprobe b01 ep4 -> pdose600 | +0,0356 [+0,0336; +0,0375] / +0,0330 [+0,0311; +0,0350] | | | |
  | Gegenprobe b01 ep8 -> pdose2000 | +0,1222 [+0,1193; +0,1252] / +0,1216 [+0,1186; +0,1246] | | | |
  | Wert 500 -> 1.000 (b21 ep1 -> b22 ep1) | | -0,0004 ns / +0,0016 [-0,0000; +0,0034] | -0,0006 ns / +0,0008 ns | +0,0006 ns / 0,0000 ns |
  | Wert 1.000 -> 2.000 (b22 ep1 -> b01 Brier-best: s1 ep2, s2 ep1) | | +0,0018 [+0,0000; +0,0037] / +0,0009 [-0,0009; +0,0025] | +0,0029 [+0,0009; +0,0050] / +0,0015 [-0,0002; +0,0033] | +0,0045 [+0,0029; +0,0060] / -0,0001 [-0,0014; +0,0013] |

  (ns = KI enthaelt 0; volle Zahlen in den Paar-Artefakten.)
  - **Policy: *nicht satt*.** Die letzte Verdopplung (pdose600 -> pdose2000) verbessert Policy-Val in beiden Seeds
    mit KI ohne 0, und sie bringt so viel wie die erste (+0,035 / +0,034 gegen +0,034 / +0,036): kein Abflachen
    sichtbar.
  - **Gegenprobe bestanden: die Policy ist datenhungrig.** pdose600 Epoche 2 schlaegt g2-b01 Epoche 4 und pdose2000
    Epoche 2 schlaegt g2-b01 Epoche 8 in beiden Seeds mit KI ohne 0. Mehr Updates auf denselben 5.600 Policy-Partien
    helfen auf Tessa-Val nicht (g2-b01 Policy-Val ep2/ep4/ep8 s1 1,3855 / 1,3873 / 1,4386), mehr Partien schon.
  - **Leseregel "Maske faellt": ERFUELLT.** pdose2000 ist bei Policy-Val in beiden Seeds besser als Stufe 0, kein
    Brier in R3-R5 ist signifikant schlechter (s2 R5 sogar signifikant besser). Die Traeger-Maske entfaellt ab dem
    naechsten Arm; g2-b25 ist damit freigegeben (Bedingung Armtabelle g2-Fenster par.5b). Die Vermutung oben (Schwarm-Policy
    aus billigerer Wert-Suche schadet) ist auf dieser Grundmenge nicht eingetreten.
  - **Wert: *offen*.** Die letzte Verdopplung verbessert in s1 alle drei Runden 3-5 mit KI ohne 0, in s2 keine:
    weder *nicht satt* (braucht beide Seeds) noch *satt* (s1 verbessert signifikant). Die erste Verdopplung ist in
    beiden Seeds ohne signifikante Verbesserung in R3-R5 (s2 R3 an der Grenze). Die Stufe 4.000 (Fortsetzung oben)
    ist damit nicht ausgeloest; Nutzer-Entscheid.
  - **Mitberichtet (g2-Val-Split, Manifeste `epoch_history`, 40 Dateien):** Epoche des Minimums Policy-Val bei
    g2-b19/g2-b20 in beiden Seeds Epoche 2 von 2; Brier-Minimum g2-b21 und g2-b22 in beiden Seeds Epoche 1, g2-b01
    s1 Epoche 2, s2 Epoche 1. Abstand Policy Train zu Val in Epoche 2: g2-b01 0,020 / 0,021, pdose600 0,017 / 0,019,
    pdose2000 0,017 / 0,018 (mehr Policy-Daten, kleinere Schere). Wert-Verlust Train zu Val in Epoche 1: g2-b21
    0,108 / 0,107, g2-b22 0,100 / 0,097, g2-b01 0,082 / 0,087 (Einheit `value_loss` des Rezepts): die kleineren
    Wert-Stufen passen sich schon in Epoche 1 staerker an.

## Schluss (2026-12-14)

Vom Nutzer am 2026-12-14 geschlossen ("kannst schliessen"). Stufe 4.000 nicht ausgeloest; Wert-Dosis bei Bedarf in einer neuen Prereg. Kein weiterer Bau unter dieser Prereg.
