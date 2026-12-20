<!-- STATUS: ENTSCHIEDEN | Frage: Wo liegt lambda ohne Traeger-Maske auf eigenen Partien, braucht es die Beimischung des Suchwerts, und lernt der Wertkopf die Trainingspartien auswendig? | Beleg: Wertverfall waechst mit lambda (Kopplungs-Hypothese widerlegt), Beimischung noetig (par.3); kein Sweep-Punkt in der Arena von g2-b28 unterscheidbar, 0,15 gepoolt z -1,71 (par.4); Auswendiglernen auf Partie-Ebene gestuetzt (par.5); direkter Test g2-b31 (Partie-Maske): keine Lesung erfuellt, Wiederholung ist nicht der Hebel (par.7). -->
# lambda-Sweep ohne Traeger-Maske (g2-b08, g2-b17, g2-b18, g2-b27) und Train/Val-Brier-Test

Ausgelagert am 2026-12-04 aus `PREREG_entity_g2_window.md` par.5b (Absaetze zum lambda-Sweep bis einschliesslich Train/Val-Brier-Test) (Nutzer: *"die stammdatei ist viel zu gross"*); der Text ist woertlich verschoben, angepasst sind nur
Ueberschriften und Querverweise. Bezeichnungen wie im Herkunftstext: "Stammdatei" und "Haupt-Prereg" meinen
`PREREG_entity_search_generations.md`; Verweise auf Absaetze, die im Fenster geblieben sind, lauten "g2-Fenster
par.X" (`PREREG_entity_g2_window.md`). Die Nutzer-Entscheide 2026-12-04 zum Sweep (Leseregel "lambda je Runde" neu gefasst, Nachrechnungen) und g2-b31 bleiben im Fenster par.5b. (Stand 2026-12-08: die erledigten Nutzer-Entscheide stehen jetzt hier in par.6, g2-b31 in par.7; die offenen Punkte 2 und 5 im Fenster par.8; danach am selben Tag woertlich verschoben nach `PREREG_entity_g3_window.md` par.11 B.)

## par.1 Plan des Sweeps

**Zu g2-b08, g2-b17, g2-b18 (Nutzer 2026-12-03: *"b08 auch mit einem lambda sweep?"*, auf den Vorschlag des Koordinators *"ja"*):**
vier Punkte 0,15 / 0,3 / 0,5 / 0,7 statt des Paars 0,3 gegen 0,5. Grund: die Reihe 0,7 / 0,5 / 0,3 war auf dem
Tessa-Korpus monoton und am Rand offen (Stammdatei par.6c), auf eigenen Partien kann sich das Optimum in beide
Richtungen verschieben, und zwei Punkte zeigen eine Richtung, aber keinen Knick. Drei zusaetzliche Arme, je 2
Seeds. Offline entscheidbar (Brier und U-Brier je Runde gegen den reinen Ausgang). Kein Punkt bei 0 (HERLEITUNG:
dort lernt der Kopf nur den eigenen Suchwert und kann sich selbst bestaetigen). Regel vor dem Lauf festzulegen.

**Umstellung des Sweeps und Punkt 1,0 (Nutzer 2026-12-03: *"haben wir eigentlich schon einen beweis dass wir lambda
ueberhaupt brauchen?"*, auf den Vorschlag des Koordinators *"Ja, aufnehmen"*; nichts davon trainiert):**
- **Lage (gelesen, Wertziel par.10.35):** belegt ist nur die Reihe 0,7 / 0,5 / 0,3 auf dem Tessa-Korpus, Brier gepoolt
  0,19621 / 0,19603 / 0,19559 (je 2 Seeds, beste Epoche 2), Abstand 0,3 gegen 0,5 je Runde 0,0004 bis 0,0006 und nur in
  R1 signifikant. Ein Arm ohne Beimischung steht in Wertziel par.10.28 (nachgelesen 2026-12-03): M1b, Arm "rest" (ohne Beimischung)
  gegen mixflat (lambda 0,5), Tessa-Val-Satz 150 Dateien, Seeds gepoolt: mixflat in Epoche 1 in keiner Runde
  schlechter und in R1-R3 signifikant besser (R1 -0,00169 [-0,00259; -0,00074], R2 -0,00187, R3 -0,00132), in Epoche 2
  in allen fuenf Runden besser; Verdikt dort "Die Beimischung traegt". Das ist ein Offline-Beleg auf dem Tessa-Korpus
  (Lehrer Tessa; Start und Traeger-Stand der M1b-Laeufe hier NICHT nachgelesen), kein Beleg auf eigenen Partien ohne Maske;
  g2-b27 ist die Wiederholung dieser Frage im neuen Aufbau. Keine Arena lambda gegen lambda.
- **Neuer Punkt g2-b27: lambda 1,0** in allen Runden, sonst wie g2-b25.
- **Der ganze Sweep laeuft ohne Traeger-Maske, 8 Epochen, Epochen-Checkpoints, lr_t_max 12** (Rezept wie g2-b25, nur
  lambda geaendert; Monolith von g2-b20/g2-b25). Bezugspunkt 0,3 ist damit g2-b25, nicht mehr g2-b01. Grund: die Maske
  ist nach `PREREG_entity_g2_dose_curve.md` par.7b gefallen, und die Hypothese unten ist mit Maske nicht sichtbar.
- **Hypothese "Kopplung ueber die Suche" (HERLEITUNG, ungeprueft):** bei lambda 0,3 stammt der groessere Teil des
  Wertziels aus dem Suchwert der Wurzel, das Policy-Ziel aus derselben Suche. Ohne Maske lernt der Rumpf auf allen
  Schwarm-Partien die Suche nachzubilden, und der Wertkopf passt sich schneller ueber. Stuetze: Nachtrag zu g2-b25
  ("Epochenverlauf gegen g2-b01", `PREREG_entity_g2_carrier_mask_arena.md` par.2). Zweiter Kandidat fuer denselben Effekt, den lambda allein nicht trennt: 14.000
  der 20.000 Schwarm-Partien stammen von Tessa und v34 (anderer Lehrer).
- **Leseregel (vor dem Lauf):** je Arm und Seed aus `epoch_history` (g2-Val-Split) die Epoche des Brier-Minimums, die
  Epoche des Policy-Minimums und der Brier-Anstieg vom Minimum bis zur Policy-Epoche; dazu Brier und U-Brier je Runde
  auf dem Tessa-Val-Satz gegen den reinen Ausgang, gepaart gegen g2-b25 mit Datei-Bootstrap. Die Hypothese gilt als
  gestuetzt, wenn der Brier-Anstieg bis zur Policy-Epoche in beiden Seeds monoton mit lambda faellt; als widerlegt,
  wenn er bei 1,0 nicht kleiner ist als bei 0,3. "Beimischung noetig" gilt als belegt, wenn 1,0 am eigenen
  Brier-Minimum in mindestens einer der Runden 3-5 in beiden Seeds signifikant schlechter ist als der beste Punkt
  darunter; sonst nicht belegt. Geprueft 2026-12-04 (`train.py:1151-1167`): `value_val_brier` im Manifest rechnet
  P(Sieg) = (pred_v + 1) / 2 gegen den rohen, ungeblendeten Ausgang (`wdl_outcome`), nicht gegen die lambda-Mischung;
  die Zahl ist also zwischen den lambda-Punkten vergleichbar. Tragende Groesse fuer "Beimischung noetig" bleibt wie
  registriert der Tessa-Val-Brier (150 Dateien, mit KI); der Val-Split der eigenen Partien hat 40 Dateien.
- ~~Arena erst nach dem Offline-Befund und nur fuer den besten Punkt gegen g2-b25.~~ ERSETZT 2026-12-03 durch die
  Auswahlregel im Absatz "Auswahlregel des Arena-Stands" (g2-Fenster par.5b): offline wird nur ausgesiebt, in die Arena geht jeder
  Punkt, der die Regel besteht. Die Leseregel oben bleibt als Diagnose der Hypothese.
- **Vorbereitet 2026-12-03 (Nutzer: *"wir werden auf dieser maschine dem lambda sweep angehen"*), nichts gestartet:**
  Rezept `models/entity_g2_lambda_sweep.recipe.json` (aus dem b25-Rezept abgeleitet, Klassen `lam015` / `lam05` /
  `lam07` / `lam10`, geaendert nur `value_target_lambda_by_round`), Kette `tools/chains/entity_g2_lambda_sweep.ps1`
  (Hauptmaschine; erst Seed 1 aller Punkte, dann Seed 2, innerhalb eines Seeds 1,0 zuerst; nur Training, 8 Laeufe).
  Gelesen: lambda ist das Gewicht des Ausgangs (`engine/py/corpus_dataset.py`, `prepare_margin_side_mix`), 1,0 also
  der reine Ausgang; der Punkt ist als Liste gesetzt, damit derselbe Codepfad laeuft wie bei den anderen. Monolith
  `.cache_ff513b06368d.h5`, Val-Cache `.cache_caf6bcd32630.h5`, Manifest pdose2000 und `alphazero_g1-b58.pth` liegen
  auf der Hauptmaschine vor. UNGEPRUEFT: dass lambda den Cache-Schluessel nicht aendert (Pruefung beim Start: Log
  `Schluessel ff513b06368d bestaetigt`, sonst abbrechen und NICHT neu mergen).

## par.2 Rundentabelle des Sweeps (Registrierung)

**Rundentabelle des Sweeps (Nutzer 2026-12-04: *"du siehst dir nur den gesamten wert kopf und policy an, aber nicht
ueber die runden hinweg. es ist bekannt dass runde 1 staerker durch die partieausgang verzerrt wird als runde 5"*;
registriert VOR dem Lauf, Diagnose):** `epoch_history` traegt nur einen gepoolten Brier und einen gepoolten
Policy-Verlust je Epoche (geprueft am Manifest von g2-b27s1: keine Felder je Runde), die Kopplungs-Lesung oben ist
also ueber alle Runden gemittelt. **Messung:** Brier je Runde R1-R5 gegen den reinen Ausgang auf dem Tessa-Val-Satz
(150 Dateien, Einheit Brier je Zustand, Runde des Zustands) fuer jede der 8 Epochen jedes lambda-Punkts und beider
Seeds, dazu je Runde der Brier des Suchwerts und der Konstanten; gepaart mit Datei-Bootstrap jeder Punkt gegen
lambda 0,3 an DERSELBEN Epoche. Dafuer wertet die Auswertungskette g2-b25 an allen acht Epochen aus
(`lambda_sweep_g2-b25sN_epochs_val_eval.json`, gleiche Val-Liste und Umgebung wie die Auswahlregel); die Tabelle baut
`tools/probes/lambda_sweep_readout.py` (Block `rounds`). Die Policy gibt `checkpoint_val_eval.py` nur gepoolt aus
(`policy_val_loss_pooled`), sie steht je Epoche, nicht je Runde. **Leseregel:** "lambda je Runde" ist gestuetzt, wenn
in beiden Seeds ein hoeheres lambda in R1 oder R2 signifikant schlechter ist als 0,3 und in R5 an derselben Epoche
nicht schlechter (oder besser); dann waere ein Arm mit rundenabhaengigem `value_target_lambda_by_round` (frueh tief,
spaet hoch) der Folgekandidat, als eigener Arm nach Nutzer-Entscheid. Ist der Schaden in allen Runden gleich
gerichtet, bleibt es bei der gepoolten Lesung. Die Auswahlregel des Arena-Stands (R3-R5) bleibt davon unberuehrt.
**NEU GEFASST 2026-12-04 (Nutzer: *"2 neu fassen"*), siehe g2-Fenster par.5b, Absatz "Nutzer-Entscheide 2026-12-04" (seit 2026-12-08: Wortlaut der Neufassung im g2-Fenster par.8, "Offene Nachrechnungen"; danach am selben Tag verschoben nach `PREREG_entity_g3_window.md` par.11 B); die Fassung hier gilt nur noch fuer die schon registrierte Lesung des Sweeps.**

## par.3 ERGEBNIS lambda-Sweep ohne Maske

**ERGEBNIS lambda-Sweep ohne Maske (2026-12-04; 8 Trainings, je 8 Epochen, Sweep 24.501 s, je Training 3.005 bis
3.145 s; Auswertungskette `tools/chains/entity_g2_lambda_sweep_select.ps1` 1.240 s; Cache-Schluessel `ff513b06368d`
bei jedem Lauf bestaetigt):**
- **Kopplungs-Hypothese: WIDERLEGT nach der Leseregel, in beiden Seeds** (`lambda_sweep_readout.json`, Block
  `coupling_verdict`; Grundmenge g2-Val-Split 40 Dateien, gepoolter Brier gegen den rohen Ausgang aus `epoch_history`,
  ein Lauf je Zelle, ohne KI). Brier-Anstieg vom Minimum bis zur Policy-Epoche (in allen 10 Laeufen Epoche 7) fuer
  lambda 0,15 / 0,3 / 0,5 / 0,7 / 1,0: Seed 1 +0,00626 / +0,00783 / +0,01110 / +0,01612 / +0,02786, Seed 2 +0,00451 /
  +0,00619 / +0,00956 / +0,01339 / +0,02596. Der Anstieg WAECHST monoton mit lambda, er faellt nicht; mehr reiner
  Ausgang macht das Ueberpassen des Werts staerker, nicht schwaecher. Policy-Minimum in derselben Reihenfolge: Seed 1
  1,2758 / 1,2761 / 1,2766 / 1,2774 / 1,2797, Seed 2 1,2779 / 1,2770 / 1,2775 / 1,2789 / 1,2799.
- **"Beimischung noetig": BELEGT** (`lambda_sweep_readout_admixture_pairs_s{1,2}.json`; Tessa-Val-Satz 150 Dateien,
  302.995 Zustaende, Brier je Zustand, Datei-Bootstrap, Differenz Bezug minus 1,0). lambda 1,0 an Epoche 1 gegen 0,7 an
  Epoche 1: R3 -0,00139 [-0,00202; -0,00071] (Seed 1), -0,00116 [-0,00173; -0,00066] (Seed 2), R4 in beiden Seeds
  ebenfalls ganz unter 0; gegen 0,5 an Epoche 1 dasselbe Bild (R3 -0,00195 / -0,00151, beide KI unter 0). Die Paare
  gegen 0,15 und 0,3 stehen im Artefakt, vergleichen aber in drei von vier Faellen Epoche 2 gegen Epoche 1 und tragen
  das Urteil nicht.
- **Auswahlregel des Arena-Stands** (`arena_epoch_g2-bNNsN.json`, Bezug g2-b25sN Epoche 2): g2-b27 (1,0) und g2-b18
  (0,7) in beiden Seeds KEIN Arena-Stand (jede Epoche in R3 oder R4 schlechter); g2-b17 (0,5) Seed 1 kein Arena-Stand,
  Seed 2 Epoche 3 (Policy 1,2907 gegen 1,2982; R2 dabei -0,00266 [-0,00462; -0,00088], R2 steht nicht in der Regel);
  g2-b08 (0,15) Seed 1 Epoche 2 (Policy 1,29698 gegen 1,29718, praktisch gleich), Seed 2 Epoche 3 (Policy 1,2900 gegen
  1,2982). In keinem Lauf besteht eine Epoche ab 4. Der Policy-Gewinn der gewaehlten Staende ist der einer Epoche mehr,
  nicht der von lambda (HERLEITUNG: g2-b25 selbst hat an Epoche 3 Policy 1,2899 in Seed 2, `epoch_history`).
- **Rundentabelle** (`lambda_sweep_readout_rounds_pairs_s{1,2}.json`, 32 Paare je Seed gegen lambda 0,3 an derselben
  Epoche; Zellen ueber alle Zustaende der Runde, n R1 57.147, R2 67.540, R3 65.846, R4 63.659, R5 48.803): der Schaden
  hoeherer lambda ist in ALLEN Runden gleich gerichtet und am groessten in R2 und R3, nicht in R1. An Epoche 8, lambda
  1,0 gegen 0,3, Seed 1 / Seed 2: R1 0,2501 gegen 0,2415 / 0,2495 gegen 0,2409 (1,0 liegt damit auf der Konstanten
  0,2500), R2 0,2656 gegen 0,2333 / 0,2658 gegen 0,2319, R3 0,2488 gegen 0,2168 / 0,2473 gegen 0,2154, R4 0,1952 gegen
  0,1739 / 0,1966 gegen 0,1751, R5 0,1040 gegen 0,0963 / 0,1050 gegen 0,0979. R5 ist am wenigsten empfindlich: lambda
  0,5 ist dort in Seed 2 an keiner Epoche signifikant schlechter, in Seed 1 nur an Epoche 4 und 5; signifikant BESSER
  ist ein hoeheres lambda in R5 nur an Epoche 1 von Seed 1 (0,0992 gegen 0,0998). Nach dem Buchstaben der Leseregel ist
  "lambda je Runde" damit gestuetzt (lambda 0,5 in R2 ab Epoche 3 in beiden Seeds signifikant schlechter, in R5 an
  Epoche 3 nicht); die Regel trennt aber schlecht, denn zugleich ist der Schaden ueberall gleich gerichtet, und ein
  hoeheres lambda bringt in R5 keinen Gewinn. Lesung des Koordinators (HERLEITUNG): ein rundenabhaengiges lambda mit
  hohem R5 kostet in R5 wenig, gewinnt dort aber auch nichts; der Hebel liegt bei TIEFEREM lambda in R2 bis R4.
- **lambda 0,15 gegen 0,3:** an Epoche 1 und 2 kein Unterschied; ab Epoche 3 ist 0,15 in R3 in beiden Seeds
  signifikant besser (Epoche 7: +0,00231 [+0,00120; +0,00344] / +0,00265 [+0,00150; +0,00374]), in R4 ab Epoche 6
  (Seed 1) bzw. 5 (Seed 2), in R5 nie; Policy an Epoche 7 +0,00056 [+0,00008; +0,00103] / +0,00054 [+0,00014;
  +0,00095]. Die Reihe ist bis zum unteren Rand monoton, der Rand ist offen; ein Punkt unter 0,15 ist nicht gemessen
  (Nutzer-Entscheid). 0,15 bremst den Verfall, hebt ihn aber nicht auf: auch dort besteht keine Epoche ab 4.
- **Folge:** der reine Ausgang als Ziel verschlechtert den Kopf mit jeder Epoche. Zum Vergleich der Brier des
  Suchwerts R1-R5: 0,2387 / 0,2221 / 0,1994 / 0,1615 / 0,0954, allerdings nur auf der Teilmenge mit Suchwert (n 43.479
  / 44.306 / 44.026 / 42.638 / 30.936) und damit nicht zellengleich mit der Tabelle; in R1 bis R4 liegt er unter jedem
  Netzstand der Tabelle, in R5 gleichauf. Arena-Kandidaten nach der Regel: g2-b08s1 Epoche 2, g2-b08s2 Epoche
  3, g2-b17s2 Epoche 3, je gegen g2-b28sN (A1, Export, Paritaet vorher). Kette (VOR dem Lauf, nur syntaktisch
  geprueft): `tools/chains/entity_g2_lambda_sweep_arena.ps1`; A1 mit der Rezeptklasse des Arms (seinem lambda) und
  seinem eigenen Trainings-Manifest, Spec gleich g2-b28sN (die mit der von g2-b01sN identisch ist, geprueft per
  Diff der s1-Dateien), Arena in der registrierten Bauform. Erwartung des Koordinators (HERLEITUNG, vor dem Lauf):
  g2-b08s1 Epoche 2 ist offline von g2-b25s1 Epoche 2 nicht zu unterscheiden, dort ist kein Unterschied zu
  erwarten; die beiden Epoche-3-Staende messen vor allem "eine Epoche mehr Policy bei gehaltenem Wert".

## par.4 Arenen der Sweep-Punkte gegen g2-b28sN, auch je Runde

**ERGEBNIS Arenen der Sweep-Punkte gegen g2-b28sN (2026-12-04; drei Ketten nacheinander, kein anderer Lauf dieser Sitzungsfamilie gemeldet):
kein Punkt unterscheidet sich nachweisbar von g2-b28.** Bauform wie registriert (A = g2-b28sN, B = Sweep-Punkt,
gespiegelt, @400, c_puct 1,5, Blockgroesse 5, Basis-Seed 20263101, feste 200 Paare, `MOSAIC_ENTITY_NATIVE=1`).
Grundmenge je Zeile: 200 Paare = 400 Partien = 40 Bloecke zu 5 Paaren; Einheit Margin: Punkte je Partie, B minus
A, Mittel und SE ueber die Blockmittel (aus `per_pair_scores` nachgerechnet).

| B (lambda, Epoche) | A | Margin B minus A | SE | z | Siege B : A | Artefakt |
|---|---|---|---|---|---|---|
| g2-b08s1 (0,15, Ep. 2) | g2-b28s1 | -0,49 | 0,967 | -0,51 | 193 : 207 | `paired_g2-b28s1_vs_g2-b08s1_s20263101_fixed200.json` |
| g2-b08s2 (0,15, Ep. 3) | g2-b28s2 | -1,82 | 0,945 | -1,93 | 190 : 210 | `paired_g2-b28s2_vs_g2-b08s2_s20263101_fixed200.json` |
| g2-b08 gepoolt (80 Bloecke) | g2-b28 | -1,16 | 0,676 | -1,71 | 383 : 417 | beide |
| g2-b17s2 (0,5, Ep. 3) | g2-b28s2 | +1,22 | 0,667 | +1,82 | 206 : 194 | `paired_g2-b28s2_vs_g2-b17s2_s20263101_fixed200.json` |

- **Lesung:** keine Zeile erreicht z >= 2 oder z <= -2. lambda 0,15 liegt in beiden Seeds unter g2-b28, lambda 0,5
  (ein Seed, weil Seed 1 keinen Arena-Stand hat) darueber; ein Ein-Seed-Wert mit z +1,82 ist kein Beleg fuer 0,5.
  Die Erwartung "g2-b08s1 ohne Unterschied" ist eingetreten; die Epoche-3-Staende zeigen in entgegengesetzte
  Richtungen und stuetzen damit "eine Epoche mehr Policy hilft" nicht.
- **Abnahmen vor der Arena:** A1 in allen drei Laeufen ohne Runde R1-R4, deren Block im Brier signifikant schlechter
  als der Hauptkopf ist (`round_block_posttrain_g2-b08s1.json`, `_g2-b08s2.json`, `_g2-b17s2.json`, Pruefhaelfte 75
  Dateien, beide Lesarten mit und ohne Fruehstopp); Paritaet nativ gegen PyTorch bestanden, groesste Abweichung
  3,1e-05 / 3,8e-05 / 3,4e-05 bei Toleranz 1e-03 (n = 600 Zustaende je Lauf).
- **Standard-Kennzahlen** (Mittel je Partie, n = 400 Bretter je Seite; B / A; Quellen `arena_columns_<v>_vs_b28_`
  und `plate_points_<v>_vs_b28_s20263101.json`):

| Kennzahl | b08s1 / b28s1 | b08s2 / b28s2 | b17s2 / b28s2 |
|---|---|---|---|
| eigene Punkte | 56,60 / 57,09 | 55,82 / 57,65 | 57,01 / 55,80 |
| volle Spalten | 0,943 / 1,033 | 0,915 / 1,063 | 1,018 / 1,003 |
| Spalten >= 4 | 2,29 / 2,35 | 2,29 / 2,35 | 2,26 / 2,34 |
| Spalten >= 3 | 3,31 / 3,35 | 3,27 / 3,33 | 3,23 / 3,42 |
| Reihen: Fuellung Summe | 18,17 / 17,99 | 17,77 / 18,38 | 17,72 / 18,32 |
| Reihen: lange vollendet | 3,13 / 3,12 | 3,10 / 3,19 | 3,01 / 3,15 |
| Strafleiste | 9,19 / 8,91 | 8,77 / 9,37 | 8,78 / 9,76 |
| Endwertung (Platten gesamt) | 7,59 / 7,88 | 7,50 / 8,31 | 8,04 / 7,65 |

- **Plattenpunkte je Kriterium, gepaart A minus B** (Grundmenge: Paare mit aktivem Kriterium, 61 bis 89 Paare):
  Vertikale Reihen sind das einzige Kriterium, das in beiden lambda-0,15-Arenen gleich gerichtet und mit KI ohne
  Null ausfaellt: +1,89 [+0,67; +3,12] (Seed 1) und +1,43 [+0,25; +2,62] (Seed 2), je n = 61 Paare; gegen g2-b17s2
  -0,69 [-1,80; +0,42]. Diagonale Reihen wechseln zwischen den Seeds das Vorzeichen (-0,48 / +0,54, beide KI ohne
  Null), also kein Befund. Gegen g2-b17s2 schliesst kein Kriterium die Null aus; dort traegt die Strafleiste
  (g2-b28s2 +0,98 Strafpunkte mehr, KI [+0,12; +1,85], n = 200 Paare).
- **Laufzeit:** Ketten 3.870 / 3.948 / 3.863 s; davon Arena 3.162 / 3.206 / 3.174 s (7,90 / 8,02 / 7,93 s je
  Partie, 14 Threads), A1 666 / 698 / 649 s.

**Dieselben drei Arenen JE RUNDE gelesen (Nutzer 2026-12-04: *"werte die arenen auch rundenspezifisch aus. wir
sollten viel mehr auf die runden schauen als alles zu mitteln und uns dann zu wundern"*; nachtraeglich, keine
vorregistrierte Entscheidungsmetrik, also DIAGNOSE):** das Partie-Mittel "kein Unterschied" verdeckt, dass die
Sweep-Punkte frueh vorn liegen und spaet verlieren, und dass die beiden Epoche-3-Staende anders spielen als g2-b28.
- **Werkzeug:** `tools/probes/arena_round_breakdown.py` (neu; reiner Parser des Partie-Logs, jede Zeile traegt `[Rn]`;
  keine Engine, kein Netz, 1 Thread). Artefakte `arena_rounds_g2-b08_vs_b28_s20263101.json` (beide Seeds und gepoolt)
  und `arena_rounds_g2-b17s2_vs_b28_s20263101.json`. Grundmenge: Bretter je Modell und Runde, 400 je Seite und Arena;
  Einheit Punkte bzw. Anzahl je Brett und Runde; gepaart B minus A in derselben Partie, Mittel und z ueber die
  Blockmittel (40 Bloecke je Arena, 80 gepoolt). Waechter: Startstand 5 plus Rundensalden plus Endwertung gleich
  `scores` in 1.200 von 1.200 Partien; Seitenzuordnung 1.200 von 1.200; der Endstand der Auswertung trifft die
  registrierten Margins (-0,49 / -1,82 / -1,16 / +1,22). Der Rundensaldo ist der mitgefuehrte Stand (bei 0 geklemmt,
  wie im Spiel), nicht die Rohsumme der Posten.
- **Margin kumuliert nach der Runde (B minus A, ohne Endwertung; z in Klammern):**

| Arena | R1 | R2 | R3 | R4 | R5 | Endwertung | Endstand |
|---|---|---|---|---|---|---|---|
| g2-b08s1 (0,15, Ep. 2) | -0,06 (-0,48) | +0,53 (+1,98) | +0,60 (+1,20) | +0,60 (+0,84) | -0,20 (-0,24) | -0,30 (-0,64) | -0,49 (-0,51) |
| g2-b08s2 (0,15, Ep. 3) | +0,16 (+1,32) | +0,38 (+1,22) | +0,30 (+0,59) | -0,82 (-1,18) | -1,01 (-1,33) | -0,82 (-1,84) | -1,82 (-1,93) |
| 0,15 gepoolt | +0,05 (+0,64) | +0,45 (+2,22) | +0,45 (+1,27) | -0,11 (-0,22) | -0,60 (-1,09) | -0,55 (-1,75) | -1,16 (-1,71) |
| g2-b17s2 (0,5, Ep. 3) | +0,44 (+3,75) | +1,04 (+3,46) | +0,88 (+2,31) | +0,43 (+0,70) | +0,82 (+1,36) | +0,39 (+1,62) | +1,22 (+1,82) |

- **Rundensaldo je Runde (B minus A):** g2-b08s1 -0,06 / +0,58 (z +2,08) / +0,08 / -0,01 / -0,80 (z -1,49);
  g2-b08s2 +0,16 / +0,22 / -0,07 / **-1,13 (z -2,67)** / -0,18; g2-b17s2 **+0,44 (z +3,75)** / +0,59 (z +2,02) /
  -0,16 / -0,45 / +0,40. In allen drei Arenen gewinnt der Sweep-Punkt R2 und gibt in R4 nichts dazu oder ab; bei
  lambda 0,15 kommt der Rueckstand aus R4, R5 und der Endwertung, nicht aus dem fruehen Spiel.
- **Die beiden Epoche-3-Staende spielen sparsamer als g2-b28 (Epoche 2), der Epoche-2-Stand g2-b08s1 nicht** (Summe
  ueber die fuenf Runden, B minus A je Brett; g2-b08s2 / g2-b17s2 / zum Vergleich g2-b08s1):
  - Tiling-Punkte -2,70 (z -4,03) / -2,47 (z -4,12) / +0,23 (z +0,41); gelegte Steine -0,38 (z -4,18) / -0,45
    (z -5,63) / +0,08.
  - im Drafting vollgemachte Musterreihen -0,43 (z -4,12) / -0,49 (z -5,05) / +0,12.
  - Kosten gezogener Kuppelplatten -0,83 (z -5,02) / -1,14 (z -6,57) / -0,25 (z -1,34), in R1 bis R4 jede Runde
    gleich gerichtet.
  - Startspielerstein -0,57 (z -5,74) / -0,82 (z -7,24) Nahmen je Partie / +0,15; Rundenstrafe -1,75 (z -3,62) /
    -2,62 (z -5,84) / +0,59.
  - Der Tausch geht verschieden aus: bei g2-b17s2 uebersteigt die gesparte Strafe den Verlust an Tiling-Punkten
    (frueher Vorsprung, in R5 -1,02 Strafe bei z -4,38), bei g2-b08s2 nicht (R4: Tiling -1,29 bei z -3,74, davon
    vertikal -0,78 bei z -3,13).
- **Vertikaler Anteil der Tiling-Punkte**, lambda 0,15 gepoolt: -0,98 (z -3,38) ueber die Partie, am staerksten in R4
  (-0,42, z -2,35); das ist die Runden-Seite des Befunds "g2-b28 holt mehr aus Vertikalen Reihen" oben.
- **Lesung (HERLEITUNG):** der sichtbare Stilunterschied haengt an der Epoche (3 gegen 2), nicht erkennbar an lambda:
  beide Epoche-3-Staende zeigen ihn bei lambda 0,15 und 0,5, der Epoche-2-Stand bei lambda 0,15 nicht. Epoche und
  Seed sind bei lambda 0,15 aber vermengt (Seed 1 Epoche 2, Seed 2 Epoche 3), und es gibt je Zelle einen Lauf; ein
  Beleg ist das nicht. Vorbehalt Mehrfachtest: 15 Groessen mal 6 Zellen je Arena, einzelne |z| um 2 sind zu erwarten;
  getragen wird die Lesung nur von den Zeilen mit |z| ueber 3, die in beiden Epoche-3-Arenen gleich gerichtet sind.
- **Nicht enthalten:** Wert- oder Policy-Guete je Runde aus der Arena (der Log traegt keine Netzausgaben); die
  Offline-Seite dazu steht in der Rundentabelle des Sweeps.

## par.5 Train/Val-Brier-Test nach dem Sweep

**Train/Val-Brier-Test nach dem Sweep (Nutzer 2026-12-04: *"nimm den train/val brier test nach dem sweep auf"*;
registriert VOR dem Lauf; ERGEBNIS registriert 2026-12-04, beide Lesungen gestuetzt):**
- **Anlass:** g2-b27s1 (lambda 1,0) hat das Brier-Minimum in Epoche 1 (0,18568) und steigt bis Epoche 8 auf 0,21760;
  g2-b25s1 (lambda 0,3) steigt vom Minimum (Epoche 1, 0,18434) bis zur Policy-Epoche 7 um +0,0078, g2-b27s1 um
  +0,0279 (`epoch_history`, Val-Split der eigenen Partien, 40 Dateien, ein Seed, ohne KI). Die Unterstichprobe
  `margin_value_subsample_q` 0,25 zieht je Epoche neu, aber INNERHALB jeder Partie (`engine/py/margin_dist.py`,
  `value_subsample_mask`): jede Partie ist in jeder Epoche mit rund einem Viertel ihrer Zeilen vertreten, und alle
  tragen denselben Ausgang.
- **Frage:** lernt der Wertkopf die Ausgaenge der Trainingspartien auswendig (Partie-Ebene), oder verschiebt sich
  seine Vorhersage auch auf den Trainingspartien (Drift, keine Luecke)?
- **Messung:** Brier gegen den reinen Ausgang je Runde und gesamt (`tools/checkpoint_val_eval.py`, Block
  `round_brier`) fuer alle 8 Epochen-Checkpoints `_p_epE` der vier Sweep-Punkte, beide Seeds, auf zwei Dateimengen
  derselben Klasse: (a) die 40 Val-Dateien des Laufs, (b) 40 Trainingsdateien, fest gezogen aus den uebrigen
  `selfplay_g1-b58-policy_*`-Dateien des Val-Pools (gleicher Erzeuger, gleiche Klasse; der Unterschied ist nur die
  Zugehoerigkeit zum Training). Grundmenge: Zustaende mit bekanntem Ausgang in je 40 Dateien; Einheit: mittlerer
  quadratischer Fehler je Zustand. Luecke = Val minus Train je Epoche, KI per Datei-Bootstrap je Menge. g2-b25
  (0,3) wird mitgemessen: seine Epochen-Checkpoints 1-8 beider Seeds liegen seit 2026-12-04 auf der Hauptmaschine
  (von der zweiten Maschine kopiert, SHA256 gleich; Nutzer: *"hol dir die b25 epochen checkpoints auch"*).
- **Leseregel:** "Auswendiglernen auf Partie-Ebene" gilt als gestuetzt, wenn bei lambda 1,0 in beiden Seeds der
  Train-Brier von Epoche 1 bis 8 faellt (KI der Differenz ganz unter 0), waehrend der Val-Brier steigt; als
  widerlegt, wenn der Train-Brier mit dem Val-Brier steigt. Zweite Lesung: waechst die Luecke an der letzten Epoche
  in beiden Seeds monoton mit lambda, wirkt die Beimischung des Suchwerts als Regularisierung. Reine Diagnose, kein
  Rezept-Entscheid; Folgerungen (etwa Unterstichprobe auf Partie-Ebene) werden eigens registriert.
- **Bau (2026-12-04, VOR dem Lauf):** Dateimengen `tools/build_train_val_brier_file_sets.py`, Kette
  `tools/chains/entity_g2_train_val_brier.ps1` (je Arm und Seed zwei Aufrufe von `checkpoint_val_eval.py`, Umgebung
  `tools/chains/entity_g2_train_val_brier_env.json`), Auswertung `tools/probes/train_val_brier_readout.py` (Test
  `tools/tests/test_train_val_brier_readout.py` [Test im Test-Review 2026-12-19 entfernt], synthetisch).
- **Dateimengen (geprueft, `evaluations/artifacts/train_val_brier_file_sets.json`):** der Val-Split steht in keinem
  Manifest; nachgerechnet wie `train.py` (Block `MOSAIC_VAL_POOL`: Fenster 2.600 Dateien, val_frac 0,0154, Pool 200
  Dateien, Split-Seed 20260707) ergibt er 40 Dateien, gleich `data/window_entity_g2_val.txt`. Die 40 Trainingsdateien
  sind `random.Random(20261204).sample` aus den 160 Pooldateien ausserhalb des Splits; alle 40 stehen in
  `data/window_entity_g2_train.txt`, und die vier vorliegenden Manifeste (g2-b27s1, g2-b18s1, g2-b25s1/s2) tragen
  weder `train_file_limit` noch `MOSAIC_DATA_EXCLUDE`. Listen: `data/train_val_brier_g2_val.txt`,
  `data/train_val_brier_g2_train.txt`. Der Beleg am Lauf selbst folgt mit der Messung: die Auswertung vergleicht den
  Val-Brier jeder Epoche mit `epoch_history` (Toleranz 1e-4) und meldet eine Abweichung als rote Pruefung.
- **Festlegungen beim Bau (VOR dem Lauf, Koordinator der Subsitzung):** gelesen wird an der Rundenmenge gesamt
  (`all_rounds`, Zeilen mit bekanntem Ausgang und Wertgewicht > 0), R1-R5 werden mitberichtet. "Faellt" heisst wie
  registriert KI der Differenz Epoche 8 minus Epoche 1 ganz unter 0; "steigt" heisst Punktschaetzer der Differenz
  > 0, das KI steht daneben; alles andere ist "nicht entschieden". "Monoton" heisst streng steigend ueber lambda
  0,15 / 0,3 / 0,5 / 0,7 / 1,0. Bootstrap 1.000 Ziehungen mit der Datei als Block; innerhalb einer Menge gepaart,
  Val und Train unabhaengig gezogen (verschiedene Dateien).
- **ERGEBNIS (2026-12-04, Lauf 07:06-07:20, `evaluations/artifacts/train_val_brier_readout.json`, Einzelartefakte
  `train_val_brier_<arm>sN_<val|train>.json`):** Lesung 1 gestuetzt, Lesung 2 gestuetzt. Alle Pruefungen PASS: Val-Brier
  jeder Epoche gleich `epoch_history` (Toleranz 1e-4, 80 Checkpoints), Version und Epoche im Checkpoint-Kopf, Dateinamen
  gleich den Listen, Umgebung gleich der Umgebungsdatei; der Val-Cache `.cache_caf6bcd32630.h5` wurde gefunden.
  Grundmenge je Checkpoint: 82.413 Zustaende (Val, 40 Dateien) und 82.584 Zustaende (Train, 40 Dateien), Rundenmenge
  gesamt; Einheit mittlerer quadratischer Fehler je Zustand; KI 95 % per Datei-Bootstrap (1.000 Ziehungen).
  - **Lesung 1 (lambda 1,0, g2-b27):** Epoche 8 minus Epoche 1, Train-Brier -0,0559 [-0,0630; -0,0491] (s1) und
    -0,0567 [-0,0626; -0,0502] (s2), Val-Brier +0,0319 [+0,0254; +0,0388] und +0,0277 [+0,0217; +0,0340]. Der Wertkopf
    wird auf seinen Trainingspartien besser (0,176 auf 0,120), auf den Val-Partien derselben Klasse schlechter (0,186 auf
    0,218 bzw. 0,213): Auswendiglernen auf Partie-Ebene, keine Drift. Dasselbe Vorzeichenmuster (Train-KI ganz unter 0,
    Val-Differenz > 0) zeigen alle 10 Laeufe, auch lambda 0,15 (Train -0,022/-0,020, Val +0,008/+0,006, s1/s2).
  - **Lesung 2 (Luecke Val minus Train an Epoche 8):** s1 0,030 / 0,038 / 0,050 / 0,066 / 0,097, s2 0,026 / 0,034 /
    0,045 / 0,061 / 0,094 bei lambda 0,15 / 0,3 / 0,5 / 0,7 / 1,0, in beiden Seeds streng steigend. Die KI benachbarter
    lambda ueberlappen (etwa s1 0,15 [0,015; 0,045] gegen 0,3 [0,023; 0,052]); "monoton" ist wie festgelegt eine Aussage
    ueber die Punktschaetzer, getrennt sind die Enden (0,15 und 1,0 in beiden Seeds disjunkt). An Epoche 1 ist die
    Luecke in keinem Lauf von 0 getrennt (bei lambda 1,0 +0,010, KI schliesst 0 ein).
  - **Laufzeit (gemessen):** Kette 833 s Wanduhr, davon Netzauswertung 817 s ueber 20 Aufrufe (0,128 s je Datei mal
    Checkpoint, cuda, 6 Threads) und einmaliger Cache-Bau der Trainingsmenge 172,8 s.
  - Reine Diagnose; Folgerungen fuer das Rezept zieht diese Messung nicht (siehe Leseregel).

## par.6 Nutzer-Entscheide 2026-12-04 (erledigte Punkte)

Ausgelagert am 2026-12-08 aus `PREREG_entity_g2_window.md` par.5b (Nutzer 2026-12-08: *"ja, lagere die grossbloecke auch aus"*), woertlich; verschoben sind die
erledigten Punkte 1, 3, 4, 6, 10 und 11. Die beiden offenen Punkte 2 (Leseregel "lambda je Runde" neu gefasst,
Anwendung auf den Sweep steht aus) und 5 (Nachrechnung "Beimischung noetig" an Epoche 1) stehen woertlich in
`PREREG_entity_g2_window.md` par.8, weil diese Datei ENTSCHIEDEN ist und keine offene Prereg die Nachrechnungen
traegt. (Seit 2026-12-08 stehen sie woertlich in `PREREG_entity_g3_window.md` par.11 B, Nutzer-Auftrag dort.) Absatzverweise ohne Dateinamen meinen das g2-Fenster, soweit der Absatz nicht hier steht; "Absatz g2-b31
unten" ist par.7.

**Nutzer-Entscheide 2026-12-04 nach Sweep, Arenen und Train/Val-Brier-Test** (Wortlaut: *"1 nicht, 2 neu fassen, 3
direkter test registrieren, 4 nein, 5 nachziehen, 11 streichen, 10 bestaetigt, 6 wird eventuell abgeloest durch die
zwei tuerme"*; die Nummern sind die der Vorlage des Koordinators):
1. **Kein Punkt unter lambda 0,15.** Der untere Rand des Sweeps bleibt offen und wird nicht gemessen.
3. **Direkter Test auf Auswendiglernen: Arm g2-b31, registriert, nicht gebaut** (Absatz "g2-b31" unten).
4. **Keine Diagnose-Arena zur Trennung von Epoche und Seed** bei lambda 0,15; die Lesung "der Stil haengt an der
   Epoche" bleibt eine Herleitung.
6. g2-b10 als Standard im Rezept: ENTSCHIEDEN, NEIN (Nutzer 2026-12-04: *"Somit sind b10 und b26 durch bzw. werden
   von den zwei tuermen abgeloest"*). g2-b10 und g2-b26 (Wertkopf-Nachtraining auf eingefrorenem Rumpf) sind
   abgeschlossen und werden kein Rezept-Standard; die Frage "Wert getrennt von der Policy trainieren" traegt ab hier
   g2-b35 (`PREREG_entity_shared_base_towers.md`). Keine Wiedervorlage.
10. Die drei Festlegungen der Auswahlregel sind BESTAETIGT (g2-b28 bleibt Epoche 2; Bezugspunkt des Sweeps g2-b25sN an
   Epoche 2; Runden 3-5).
11. pdose-Stufen auf 4 Epochen: GESTRICHEN (`PREREG_entity_g2_dose_curve.md` par.7b).

## par.7 g2-b31: Wert-Unterstichprobe auf Partie-Ebene (direkter Test auf Auswendiglernen)

Ausgelagert am 2026-12-08 aus `PREREG_entity_g2_window.md` par.5b (Absatz "g2-b31"), woertlich. Anlass ist der
Train/Val-Brier-Test dieser Datei (par.5).

**g2-b31: Wert-Unterstichprobe auf Partie-Ebene (Nutzer 2026-12-04: *"3 direkter test registrieren"*; registriert VOR
dem Bau und VOR dem Lauf):**
- **Anlass:** der Train/Val-Brier-Test (`PREREG_entity_g2_lambda_sweep.md` par.5) stuetzt "Auswendiglernen auf Partie-Ebene" in allen 10 Laeufen. Heute zieht
  `value_subsample_mask` (`engine/py/margin_dist.py:200`) je Partie rund ein Viertel der ZEILEN, in jeder Epoche neu:
  jede Partie ist in jeder der 8 Epochen vertreten und zeigt dem Wertkopf achtmal denselben Ausgang.
- **Eingriff (einziger Unterschied zu g2-b25):** die Maske waehlt Partien statt Zeilen. Jede Partie traegt den
  Wertverlust mit ALLEN ihren Zeilen in genau jeder vierten Epoche (Versatz aus hash(Partie, Seed)), in den anderen
  drei gar nicht. Zahl der Wert-Zeilen je Epoche im Erwartungswert wie bisher (ein Viertel), jede Partie wird in 8
  Epochen 2-mal statt 8-mal gesehen. Policy, `points`, lambda 0,3, Fenster, Cache und Epochenzahl wie g2-b25.
- **Bezug:** g2-b25sN (dieselben Seeds), Epochen-Checkpoints 1-8 liegen lokal.
- **Entscheidungsmetrik (vor dem Lauf, je Runde gelesen):**
  1. **Verfall gebremst:** Brier R3-R5 auf dem Tessa-Val-Satz, g2-b31 gegen g2-b25 an derselben Epoche, gepaart mit
     Datei-Bootstrap; gestuetzt, wenn g2-b31 an Epoche 7 in beiden Seeds in mindestens zwei der drei Runden
     signifikant besser und in keiner signifikant schlechter ist. R1 und R2 werden mitberichtet.
  2. **Luecke kleiner:** Val minus Train an Epoche 8 (Verfahren des Train/Val-Brier-Tests, dieselben 40 + 40
     Dateien) in beiden Seeds unter der von g2-b25 (0,038 / 0,034), mit disjunkten KI.
  3. **Nichts verloren am Anfang:** an Epoche 1 und 2 in R3-R5 nicht signifikant schlechter als g2-b25 (die Maske
     aendert, welche Zeilen zusammen im Batch stehen: weniger verschiedene Partien je Schritt).
  4. **Arena nur ueber die Auswahlregel:** besteht eine Epoche ab 4 die Regel (Bezug g2-b25sN Epoche 2), geht sie mit
     A1 gegen g2-b28sN in die Arena (Bauform wie die Sweep-Punkte), ausgewertet je Runde. Besteht keine, gibt es
     keine Arena, und der Arm ist offline entschieden.
- **Lesung:** 1 und 2 erfuellt: das Auswendiglernen haengt an der Wiederholung der Partie, die Maske wird
  Rezept-Kandidat (Nutzer-Entscheid). 2 erfuellt, 1 nicht: die Luecke schrumpft, aber der Val-Verfall hat eine
  andere Ursache. Keines: der Hebel liegt nicht in der Wiederholung.
- **Kosten (HERLEITUNG aus den Sweep-Laeufen):** zwei Trainings zu je rund 3.000-3.150 s, Auswertung rund 20 min.
- **Bau:** neuer Knopf in `train.py` und Maske in `engine/py/margin_dist.py`, Test der Maske (jede Partie genau
  2-mal in 8 Epochen, Zeilenanteil je Epoche), eigene Rezeptklasse; Knopf in den Resume-Fingerabdruck und das
  Manifest. Bau freigegeben (Nutzer 2026-12-04: *"ja alles bauen"*), Lauf freigegeben (Nutzer 2026-12-04: *"Ja, b31 starten"*): beide Seeds auf der GPU, sobald die Tests der Partie-Maske gruen sind, parallel zur Arena g2-b30 Seed 2 auf der CPU; die Trainingslaufzeit ist dann als gebremst zu markieren. Nutzer dazu: der Arm ist die Basis fuer den Wert-Turm von g2-b35 (`PREREG_entity_shared_base_towers.md` par.2).
- **ERGEBNIS g2-b31 (2026-12-05): KEINE der Lesungen erfuellt, der Hebel liegt nicht in der Wiederholung; keine
  Arena.** Training beider Seeds 2026-12-04 18:00-23:25 (Seed 2: 10.569 s, GEBREMST durch die Arena g2-b30 Seed 2).
  - **Lesung 1 (Verfall gebremst): NICHT gestuetzt.** Tessa-Val-Satz (`data/window_entity_g1_k12_val.txt`, 302.995
    Wert-Zeilen), g2-b25sN minus g2-b31sN an derselben Epoche, gepaarter Datei-Bootstrap, 95-%-KI, positiv = g2-b31
    besser (`tools/probes/dose_curve_pairs.py`, Artefakte `evaluations/artifacts/b31_vs_b25_tessa_val_eval.json` und
    `b31_vs_b25_tessa_pairs.json`). An Epoche 7: R3 -0,0075 [-0,0109; -0,0039] / -0,0052 [-0,0085; -0,0018], R4
    -0,0081 [-0,0114; -0,0049] / -0,0070 [-0,0105; -0,0032], R5 -0,0052 [-0,0075; -0,0026] / -0,0057 [-0,0084;
    -0,0029] (Seed 1 / Seed 2): g2-b31 ist in allen drei Runden und beiden Seeds signifikant SCHLECHTER. Dasselbe
    Vorzeichen mit KI ganz unter 0 an allen 8 Epochen, in R3, R4, R5 und gesamt, in beiden Seeds (48 von 48 Zellen
    R3-R5).
  - **Lesung 3 (nichts verloren am Anfang): VERLETZT.** Epoche 1: R3 -0,0092 / -0,0107, R4 -0,0095 / -0,0089, R5
    -0,0045 / -0,0029; Epoche 2: R3 -0,0100 / -0,0101, R4 -0,0097 / -0,0072, R5 -0,0043 / -0,0036; alle KI unter 0.
  - **Lesung 2 (Luecke kleiner): NICHT erfuellt, die Luecke ist groesser.** Train/Val-Brier-Test auf denselben 40 + 40
    Dateien (`train_val_brier_g2-b31sN_{val,train}.json`, Auswertung mit `train_val_brier_readout.evaluate_run`,
    Artefakt `train_val_brier_b31_vs_b25_readout.json`; Rundenmenge all_rounds, Luecke = Val minus Train, zwei
    unabhaengige Datei-Bootstraps): Epoche 8 g2-b31 +0,0439 [+0,0295; +0,0583] / +0,0393 [+0,0239; +0,0545] gegen
    g2-b25 +0,0377 [+0,0231; +0,0522] / +0,0339 [+0,0198; +0,0474]. Train-Brier Epoche 8: 0,1542 / 0,1589 gegen
    0,1559 / 0,1579; Val-Brier 0,1982 / 0,1982 gegen 0,1936 / 0,1917. Die Luecke steht bei g2-b31 schon an Epoche 2
    offen (+0,0198 / +0,0184, KI ueber 0), bei g2-b25 erst an Epoche 4. Selbstpruefung gegen `epoch_history` in allen
    vier Laeufen PASS (die Val-Liste ist der Val-Split der Laeufe).
  - **Lesung 4 (Arena ueber die Auswahlregel): keine Epoche besteht.** Gegen g2-b25sN Epoche 2 sind die Epochen 4-8
    in R3 um 0,014 bis 0,019 und in R4 um 0,012 bis 0,020 schlechter (alle KI unter 0), in R5 um 0,003 bis 0,006
    (Seed 2 Epoche 5 und 7 mit 0 am KI-Rand). Keine Arena, kein A1; der Arm ist offline entschieden.
  - **Policy (mitberichtet):** an derselben Epoche -0,0025 bis -0,0048 schlechter, alle KI unter 0, beide Seeds.
  - **Lesung (HERLEITUNG):** seltenere Wiederholung derselben Partie macht den Wertkopf nicht besser, sondern
    schlechter, bei unveraendert fallendem Train-Brier. Mit ganzen Partien je Schritt sieht der Wertkopf weniger
    verschiedene Partien je Batch und je Epoche nur ein Viertel der Ausgaenge; ob der Schaden daher kommt, ist nicht
    getrennt gemessen. Der Eindruck aus dem Trainings-Val von Seed 1 (Minimum bei Epoche 4) wiederholt sich in Seed 2
    nicht und traegt auf dem Tessa-Val-Satz nicht.
  - **Folge fuer g2-b35:** Phase 2 laeuft mit der Zeilen-Maske (`phase2_row`); `phase2_game` wird nicht gefahren.
  - **Rueckbau 2026-12-17 (Nutzer: "bau den knopf zurueck"):** `--margin-value-subsample-unit` samt Pruefung,
    Manifest-, Resume- und Checkpoint-Feldern in `train.py`, `corpus_dataset.set_value_subsample_epoch_by_game`,
    `margin_dist.value_subsample_mask_by_game` und die Schutzpruefung in `tools/probes/round_block_probe.py` sind
    entfernt; ebenso die Rezeptklassen `phase2_game` (g2-b35), `critic_game`, `critic_no_opp_game` (g2-b33/Tuerme) und
    die Klasse `base` in `models/entity_g2_b31.recipe.json` (Rezept nicht mehr lauffaehig), dazu alle Felder
    `"margin_value_subsample_unit": "row"` in den g2-Rezepten. Beleg: SHA-256 der Gewichte (`model_state`) einer
    Epoche, 40 Dateien, Seed 1, Zeilen-Maske q 0,25: vorher zweimal gleich, nachher gleich
    (`251d4b2c...ab207`); unittest `test_margin_dist_head`, `test_train_manifest_flags`, `test_train_recipe` 98 Tests OK
    (1 uebersprungen).
  - **Laufzeit der Auswertung:** Tessa-Val 32 Checkpoints 816,3 s Wanduhr (CUDA, neben dem Training g2-b35s1_p1,
    GEBREMST).
