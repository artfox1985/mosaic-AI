<!-- STATUS: ENTSCHIEDEN | Frage: Bringt ein neu trainierter Wertkopf auf eingefrorenem Rumpf (Verfahren g2-b10; auf g2-b25 als g2-b26) Spielstaerke, und wechselwirkt das mit dem Wegfall der Traeger-Maske? | Beleg: kein Arena-Signal (g2-b10 s1 +0,135, s2 +0,68 Punkte je Partie, nicht signifikant), keine Interaktion nachgewiesen in beiden Seeds (par.2, par.3). -->
# Wertkopf-Nachtraining auf eingefrorenem Rumpf: g2-b10, g2-b26 und die 2x2-Diagnose

Ausgelagert am 2026-12-04 aus `PREREG_entity_g2_window.md` par.5b (Absaetze Kopplung mit g2-b10, Schranke Rueckrichtung, Bau und Arenen g2-b10, 2x2-Diagnose, ERGEBNIS g2-b26) (Nutzer: *"die stammdatei ist viel zu gross"*); der Text ist woertlich verschoben, angepasst sind nur
Ueberschriften und Querverweise. Bezeichnungen wie im Herkunftstext: "Stammdatei" und "Haupt-Prereg" meinen
`PREREG_entity_search_generations.md`; Verweise auf Absaetze, die im Fenster geblieben sind, lauten "g2-Fenster
par.X" (`PREREG_entity_g2_window.md`). g2-b25 selbst und die Arenen ohne Maske gegen g2-b01 stehen in `PREREG_entity_g2_carrier_mask_arena.md`.

## par.1 Kopplung mit g2-b25 und Schranke Rueckrichtung

**Kopplung mit g2-b10 (Nutzer 2026-12-03: *"evtl. muessen wir b25 gleich mit b10 koppeln um ein ausgeglichenes netz
zu bekommen"*), OFFEN bis zur epoch_history von g2-b25:** liegt das Policy-Minimum ohne Maske spaeter als das
Brier-Minimum, laeuft dasselbe Verfahren auf den Epochen-Checkpoints von g2-b25 (Rumpf der Policy-besten
Epoche eingefroren, Wertkopf samt A1 neu), unter eigener Nummer **g2-b26** (g2-b10 bleibt der Arm auf g2-b01). Liegen beide Minima in derselben Epoche, laeuft b26 trotzdem (Nutzer 2026-12-03: beide Seeds, Zelle der 2x2-Diagnose unten).
**Schranke Rueckrichtung (Nutzer 2026-12-03: *"wir brauchen aber noch eine schranke falls es mal in die andere
richtung gehen sollte"*):** b10 setzt voraus, dass der Rumpf fuer die Policy noch lernt, waehrend der Wertkopf schon
ueberanpasst (Policy-Epoche >= Brier-Epoche). Liegt das Policy-Minimum VOR dem Brier-Minimum, wuerde b10 den Wertkopf
auf einem Rumpf neu trainieren, der fuer den Wert weniger gelernt hat (HERLEITUNG: hoechstens so gut wie im eigenen
Brier-Minimum, eher schlechter). Regel fuer jeden Arm und jeden Seed:
1. **Policy-Epoche >= Brier-Epoche:** b10-Verfahren auf dem Rumpf der Policy-Epoche (wie bisher).
2. **Policy-Epoche < Brier-Epoche:** KEIN b10. Der Arm nimmt den Rumpf der Brier-Epoche mit A1 wie vor b10; im
   Bericht stehen beide Epochen und die Policy-Luecke (Policy-Val der Brier-Epoche minus Policy-Minimum, Pruefhaelfte,
   mit KI).
3. **Gespiegelter Arm** (Rumpf der Brier-Epoche eingefroren, nur der Policy-Kopf neu; eigene Nummer, NICHT gebaut)
   wird erst vorgeschlagen, wenn im Fall 2 die Policy-Luecke signifikant UND groesser als 0,0119 ist. 0,0119 ist die
   Luecke von g2-b10s2 (Epoche 3 gegen 1), die in der Arena nur "nicht schlechter, Richtung positiv" ergab; die
   Schwelle steht auf einem einzigen Punkt und ist VORLAEUFIG, Wiedervorlage nach den Arenen g2-b10s1 und g2-b26.
4. **2x2-Diagnose:** faellt eine Zelle unter Fall 2 (etwa g2-b25s2), laeuft b26 dort trotzdem als Zelle, aber die
   Interaktion dieses Seeds wird nur als Hinweis berichtet, weil das Nachtraining dann auf einem anderen Rumpftyp sitzt.

## par.2 g2-b10: Bau, Erstlauf s2, s1

**Bau g2-b10 (2026-12-03, Nutzer: *"fuer den bau von b10 musst du nicht warten bis die kopplung entschieden ist"*):**
`tools/probes/round_block_probe.py --retrain-main-head [--main-head-init checkpoint|random]`. Neu trainiert wird
`value_head` (zwei Linear-Schichten auf `shared`, `neural_net.py` Margin-Zweig) mit `margin_dist_loss` wie in
train.py ueber R1-R5, dazu die Bloecke R1-R4 wie A1; Rumpf und uebrige Koepfe eingefroren. Fruehstopp des
Hauptkopfs am Brier von R5 auf der Auswahlhaelfte (die Suche liest den Hauptkopf im A1-Netz nur in R5), die Bloecke
je eigenes Minimum. Bausteine getestet (23 Tests der Sonde, Suite 848 gruen), ein ganzer Lauf steht aus. Hinweis:
bei g2-b01s1 fallen Policy- und Brier-Minimum beide auf Epoche 2, b10 auf diesem Seed waere also derselbe Rumpf wie
A1; bei s2 liegen sie auf Epoche 3 und 1. Auf der zweiten Maschine als g2-b26, Schritt 3b der b25-Anleitung (bei Kopplung).
**Erstlauf g2-b10s2 (Nutzer 2026-12-03: *"ja lass b10 auf laufen g2-b01s2 e3"*; registriert VOR dem Lauf):** Basis
`alphazero_g2-b01s2_p_ep3.pth` (Policy-Minimum von s2, 1,3366; Brier-Minimum dort Epoche 1), `--main-head-init
checkpoint`, Seed 2, Daten wie A1 von g2-b01 (Rezept `entity_g2_train`, Klasse base, Trainingsliste
`window_entity_g2_train.txt`, Tessa-Val-Satz). Zweck: (1) Funktionsprobe des Schalters im ganzen Lauf, (2)
Offline-Bericht. Gelesen wird auf der Pruefhaelfte des Tessa-Val-Satzes (75 Dateien), Datei-Bootstrap der Sonde:
Brier und U-Brier je Runde R1-R5 des neuen Hauptkopfs gegen den alten (gleicher Rumpf), dazu das b10-Netz als
Ganzes (Bloecke R1-R4, Hauptkopf R5) gegen das A1-Netz `alphazero_g2-b01s2.pth` (Epoche 1). Lesart: b10 ist
offline ein Kandidat, wenn es in keiner Runde R3-R5 signifikant schlechter ist als das A1-Netz; ueber eine Arena
entscheidet der Nutzer danach. Policy unveraendert per Konstruktion (Rumpf und Policy-Kopf eingefroren). Danach
Export (Blatt E[u]) und Paritaet wie die A1-Netze.
**ERGEBNIS offline (2026-12-03):** Sonde ohne Abbruch, 1.102 s Wanduhr (`round_block_probe_g2-b10s2.json`); Fruehstopp
des Hauptkopfs gegen den alten Kopf derselben Epoche 3: R5-Brier -0,0012 [-0,0017; -0,0007] (negativ = neu besser).
Registrierter Vergleich b10-Netz gegen A1-Netz `alphazero_g2-b01s2.pth` (`checkpoint_val_eval`, Blattwert je Runde,
`b10s2_vs_a1_pairs_checkhalf.json`; Grundmenge Pruefhaelfte Tessa-Val, n = 75 Dateien, Einheit Brier je Zustand
gegen den reinen Ausgang; positiv = b10 besser): R3 +0,0000 [-0,0021; +0,0022], R4 -0,0018 [-0,0043; +0,0006], R5
**+0,0045 [+0,0019; +0,0069]**; Policy-Val +0,0119 [+0,0092; +0,0143] (Rumpf Epoche 3 statt 1). **Lesart erfuellt:
keine Runde R3-R5 signifikant schlechter, b10 ist offline Kandidat.** Export und Paritaet bestanden (max. 3,1e-5).
**Arena g2-b10s2 (Nutzer: *"schauen wir mal ob es in der arena was bringt"*; registriert VOR dem Lauf):** gespiegelt
wie die g2-Tore, A = g2-b01s2 (A1-Netz), B = g2-b10s2, beide Spec `g2-b01s2.spec.json` (Kopie als
`g2-b10s2.spec.json`), @400, c_puct 1,5, Blockgroesse 5, Deckel 200 Paare, H1 0,65 (SPRT prueft "A besser"), Seed
20263101, 10 Threads, `MOSAIC_ENTITY_NATIVE=1`, Kette `tools/chains/entity_g2_b10s2_arena.ps1`. Lesart: H0 und
Block-z > 0 und Margin > 0 = b10 traegt; H0 ohne positives Signal = kein Gewinn; H1 = b10 schadet. Ein Seed (auf s1
fallen Policy- und Brier-Minimum zusammen, dort ist kein b10 moeglich).
**ERGEBNIS Arena g2-b10s2 (2026-12-03):** SPRT **H0 nach 50 Paaren** (100 Partien, LLR -2,99), Siege g2-b01s2
44 : 56 g2-b10s2 (Paare: 9 A beide, 15 B beide, 26 geteilt). Block-Ebene (10 Bloecke a 5 Paare, `tools/gating_block_z.py`):
Siegquote von A 0,44, **Block-z -1,41** (fuer b10 +1,41). **Margin b10 +0,68 Punkte je Partie** (Punkte 53,68 gegen
53,00; Grundmenge 50 Paare, Einheit Punktedifferenz je Partie, Block-SE 1,83, z +0,37). Nach der registrierten Lesart
(H0, Block-z > 0, Margin > 0) **traegt b10**, aber schwach: weder Siegquote noch Margin sind signifikant, der SPRT
hat frueh auf H0 gestoppt. Belegt ist "b10 nicht schlechter, Richtung positiv", kein gemessener Gewinn.
Sechs Kennzahlen (je Partie, n = 100 je Seite, A = b01s2 / B = b10s2; `arena_columns_b10s2_s20263101.json`,
`plate_points_b10s2_s20263101.json`, Differenzen A minus B mit 95-%-KI ueber die Paare):
1. Reihen: Fuellung 17,99 / 17,59, volle Zeilen 0,09 / 0,05.
2. Spalten: voll 1,03 / 1,01, max. Hoehe 5,66 / 5,67, >= 4: 2,41 / 2,28, >= 3: 3,21 / 3,26.
3. Strafleiste: 10,44 / 9,06 (A minus B +1,38 [-0,15; +2,91]).
4. Plattenpunkte: A minus B +0,82 [-0,85; +2,49]; je Kriterium alle KI ueber null, groesste Posten Vertikale Reihen
   +2,47 [-0,68; +5,63] und Diagonale +1,05 [-0,15; +2,26] fuer A.
5. Eigene Punkte: 53,00 / 53,68.
6. Margin: -0,68 / +0,68.
Bild: b10 holt etwas weniger auf den Platten und verliert weniger an der Strafleiste; beides nicht signifikant.
Laufzeit 966,5 s Wanduhr, 9,66 s je Partie, 10 Threads.
Nicht bis zum Deckel nachgespielt (Nutzer 2026-12-03: *"Nein, so lassen"*): die s2-Zelle der 2x2-Diagnose geht mit
Block-SE 1,83 (50 Paare) ein.

**Bau g2-b10s1 und Arena (Nutzer 2026-12-03: *"bau b10s1 nach der arena"*, Arena dazu als Zelle der 2x2-Diagnose
unten; registriert VOR dem Lauf):** Die Zeile oben ("kein b10 moeglich") gilt nur fuer einen ANDEREN Rumpf: auf s1
liegen Policy- und Brier-Minimum beide auf Epoche 2 (Manifest `manifest_train_g2-b01s1_p_20261203_110101.json`,
8 Epochen: Policy-Val 1,3379, Brier 0,1833), b10s1 hat also den Rumpf und die Policy des A1-Netzes, neu sind
Hauptkopf und Bloecke R1-R4. Erwartung (HERLEITUNG): kleiner als auf s2, weil der alte Kopf an seinem eigenen
Minimum steht. Basis `alphazero_g2-b01s1_p_ep2.pth`, `--main-head-init checkpoint`, Seed 1, sonst wie der Erstlauf
g2-b10s2; Offline-Vergleich gegen `alphazero_g2-b01s1.pth` auf der Pruefhaelfte (75 Dateien), Lesart wie dort
(Kandidat, wenn keine Runde R3-R5 signifikant schlechter). Die Arena laeuft unabhaengig vom Offline-Ergebnis (die
2x2-Zelle braucht die Zahl): Bauform und Seed wie die Arena g2-b10s2 (A = g2-b01s1, Spec `g2-b01s1.spec.json`,
Kopie als `g2-b10s1.spec.json`). Kette `tools/chains/entity_g2_b10s1.ps1`, Val-Umgebung
`tools/chains/entity_g2_tessa_val_eval_env.json` (Umgebung von g2-b01s1_p ohne Traeger-Manifest, wie beim Erstlauf).
Start erst nach dem Ende der Arena g2-b10s2.
**ERGEBNIS g2-b10s1 (2026-12-03):** Sonde 1.065 s, Hauptkopf-Fruehstopp Epoche 2. Offline gegen das A1-Netz
(Pruefhaelfte, 75 Dateien, positiv = b10 besser): Policy-Val 0,0 (bitgleich), Brier R1-R4 Differenzen unter 1e-9 (die
Bloecke trainieren auf gleichem Rumpf, gleichem Seed und gleichen Daten praktisch dasselbe), **R5 +0,00074 [+0,00024;
+0,00126]**. b10s1 unterscheidet sich vom A1-Netz also nur im R5-Wert. Arena: Deckel 200 Paare ohne SPRT-Entscheid
(LLR +0,63), Siege g2-b01s1 206 : 194 g2-b10s1, **174 von 200 Paaren geteilt** (16 A beide, 10 B beide).
Block-Ebene (40 Bloecke): Siegquote von A 0,515, Block-z fuer A +1,10 (fuer b10 -1,10); **Margin b10 +0,135 Punkte je
Partie** (55,145 gegen 55,01; Block-SE 0,29, z +0,46). Lesart: weder H0 noch H1, kein Signal in eine Richtung; passt zur
Erwartung (gleicher Rumpf, Kopf am eigenen Minimum). Sechs Kennzahlen (je Partie, n = 400 je Seite, A / B):
Reihenfuellung 17,95 / 17,91, volle Zeilen 0,107 / 0,107; Spalten voll 0,918 / 0,903, max. Hoehe 5,67 / 5,63, >= 4:
2,24 / 2,25, >= 3: 3,38 / 3,35; Strafleiste 9,38 / 9,08 (A minus B +0,30 [-0,03; +0,64]); Plattenpunkte A minus B
+0,23 [-0,06; +0,52]; Punkte 55,01 / 55,145; Margin -0,135 / +0,135 (`arena_columns_b10s1_s20263101.json`,
`plate_points_b10s1_s20263101.json`). Richtung wie bei s2 (b10 etwas weniger Platten, etwas weniger Strafleiste),
beides nicht signifikant. Laufzeit Arena 3.137 s, 7,84 s je Partie, 10 Threads.

## par.3 2x2-Diagnose Maske x Wertkopf-Nachtraining und g2-b26

**2x2-Diagnose Maske x Wertkopf-Nachtraining (Nutzer 2026-12-03: *"wir machen zwar schoen einfaktorielle tests. aber
ob sich dann interaktionen ergeben wissen wir eigentlich nicht"*, dann *"ja, trag beides ein"*; registriert VOR jeder
der beiden Arenen ausser der laufenden g2-b10s2):** Die Arme g2-b01, g2-b10, g2-b25 und g2-b26 bilden einen vollen
2x2-Versuch:

| | Wertkopf bleibt | Wertkopf neu (Verfahren g2-b10) |
|---|---|---|
| mit Traeger-Maske | g2-b01 | g2-b10 |
| ohne Maske | g2-b25 | g2-b26 |

- **Groesse:** Interaktion I = (M(b26 gegen b25)) - (M(b10 gegen b01)), M = mittlere Margin von B minus A je Paar
  (Punkte je Partie, gespiegelte Paare), aus den zwei gepaarten Arenen. Margin, NICHT Siegquote: die Siegquote ist
  nach oben gestaucht, zwei je fuer sich wirksame Knoepfe saehen darauf auch bei Additivitaet in Punkten
  unteradditiv aus (HERLEITUNG aus der Form der Skala).
- **Fehler auf Block-Ebene** (Blockgroesse 5). Tragen beide Arenen denselben Basis-Seed (20263101) und spielt dieselbe
  Paarnummer dieselbe Startbedingung (ANNAHME nach `PREREG_search_rng_split.md`, vor der Auswertung an zwei Records
  pruefen), wird I je gemeinsamem Block gebildet und der Fehler aus diesen Blockdifferenzen; sonst SE(I) =
  Wurzel(SE1^2 + SE2^2) aus den Block-SEs beider Arenen.
- **Seeds gleich in beiden Zeilen:** die Interaktion wird nur aus Zellen desselben Trainings-Seeds gebildet. g2-b26
  bekommt beide Seeds (Nutzer 2026-12-03: *"naja b26 wird auch beide seeds bekommen"*), damit ist s2 vollstaendig
  (b01s2, b10s2, b25s2, b26s2). s1 ist seit g2-b10s1 (Absatz "Bau g2-b10s1 und Arena") ebenfalls vollstaendig.
  Ein Paar aus verschiedenen Seeds
  wird hoechstens als Hinweis berichtet, nie als Interaktion.
- **Lesart (Diagnose, kein Tor):** |z(I)| < 2: keine Interaktion nachgewiesen (das ist KEIN Additivitaetsbeleg);
  z(I) >= 2: ueberadditiv (das Nachtraining traegt ohne Maske mehr); z(I) <= -2: unteradditiv. Die Entscheidung
  ueber jeden Arm bleibt bei seinem eigenen Paar.
- Arena g2-b26 gegen g2-b25: gleiche Bauform wie die Arena g2-b10s2 (gespiegelt, @400, Blockgroesse 5, Deckel 200
  Paare, H1 0,65, Seed 20263101); Start nach Ruecksprache (b25-Anleitung, Schritt 3b).

**ERGEBNIS g2-b26 und 2x2 (2026-12-03, zweite Maschine, Artefakte von dort uebernommen; s1-Arena mit Nachspiel auf 200 Paare):**
- **Bau:** beide Seeds auf `alphazero_g2-b25sN_p_ep7.pth` (Kopplungsfall), Umgebung wie A1 von g2-b25 (eigenes
  b25-Manifest, Val-Cache `fc527bedb0b2`), 4 Epochen, Sonde 1.229 s bzw. 1.242 s Wanduhr, 16 Threads
  (`round_block_probe_g2-b26sN.json`). Fruehstopp des Hauptkopfs (Brier V_P, Auswahlhaelfte, R5): s1 Epoche 2,
  **s2 Epoche 0, der alte Kopf blieb also unveraendert**. Die Bloecke R1-R4 reproduzieren A1 (gleicher Rumpf, Seed,
  Daten): Brier-Differenzen unter 1e-5. **g2-b26s2 ist damit praktisch g2-b25s2**, g2-b26s1 unterscheidet sich im
  R5-Kopf. Paritaet bestanden (max. 4,6e-5 bzw. 4,2e-5).
- **Offline gegen das A1-Netz** (Tessa-Val, Pruefhaelfte, n = 75 Dateien, Einheit Brier je Zustand gegen den reinen
  Ausgang, positiv = b26 besser; `b26sN_vs_a1_pairs_checkhalf.json`): Policy bitgleich, R3/R4 unter 1e-4, **R5 s1
  +0,00027 [-0,00031; +0,00081], s2 0**. Zum Vergleich g2-b10 auf g2-b01: R5 s1 +0,00074, s2 +0,0045, beide
  signifikant. Offline schrumpft der Effekt des Nachtrainings ohne Maske also auf null (s2: kein Schritt gefunden).
  Sondeninterner Nebenbefund s1: E[u]-Steigung R5 neu minus alt -0,015 (signifikant), Brier unveraendert.
- **Paarung geprueft** (Vorbedingung oben): Paare 0, 7 und 33 tragen in der b10- und der b26-Arena beider Seeds
  denselben `game_seed`, dieselbe Orientierung, dieselben Wertungsplatten und denselben Startspieler; I wird je
  gemeinsamem Block gebildet.
- **Arena b26 gegen b25** (Grundmenge Paare der Arena, Einheit Punkte je Partie, B minus A, Block-SE aus Bloecken zu
  5 Paaren): s1 zuerst SPRT H0 nach 55 Paaren (LLR -3,51), Siege 47 : 63, Margin +3,72, SE 1,31 (11 Bloecke). Der
  SPRT prueft "A besser" und stoppt auf H0, wenn B gut aussieht, die Schaetzung war nach oben verzerrt. **Nachspiel
  auf feste 200 Paare** (`paired_g2-b25s1_vs_g2-b26s1_s20263101_fixed200.json`, die ersten 55 Paare bitgleich zum
  gestoppten Lauf): Siege 186 : 214, Margin **+1,39, SE 0,93 (40 Bloecke), z +1,51**; die 145 Paare nach dem Stopp
  allein +0,51. s2: Deckel 200 Paare, 200 : 200, alle 200 Paare
  geteilt, Margin -0,07, SE 0,05 (40 Bloecke); das ist die Nullkontrolle praktisch gleicher Netze.
- **Interaktion I** (Punkte je Partie): s2 **I = -0,85, SE 1,89 (10 gemeinsame Bloecke), z -0,45**: keine
  Interaktion nachgewiesen. s1 (Nachspiel, Paarung an den Paaren 0, 7, 33, 150 geprueft): **I = +1,26, SE 0,98
  (40 gemeinsame Bloecke), z +1,28**: keine Interaktion nachgewiesen. Der fruehgestoppte Stand (I +4,40, z +3,46) ist
  damit ueberholt.
- **Lesart:** Offline bringt das Nachtraining auf g2-b25 nichts mehr (s2 kein Schritt, s1 nicht
  signifikant). Dass die Wirkung "ohne Maske verschwindet", laesst sich in der Arena NICHT belegen: schon auf g2-b01
  hatte b10 kein Arena-Signal (s1 +0,135, s2 +0,68, beide nicht signifikant), und b26 gegen b25 bleibt in s1 nach dem
  Nachspiel unter Signifikanz (+1,39, z +1,51). In keinem Seed eine nachgewiesene Interaktion. Sechs Kennzahlen des
  Nachspiels (A = b25s1 / B = b26s1, n = 400 Bretter je Seite): Reihenfuellung 18,00 / 18,06, volle Zeilen
  0,120 / 0,147; Spalten max. Hoehe 5,67 / 5,70, >= 4: 2,31 / 2,31, >= 3: 3,27 / 3,31; Strafleiste 10,34 / 9,39
  (A minus B **+0,95 [+0,23; +1,68]**); Plattenpunkte A minus B -0,29 [-0,84; +0,25]; Punkte 54,33 / 55,72; Margin
  -1,39 / +1,39. Einziger signifikanter Posten: b26 verliert weniger an der Strafleiste (Richtung wie b10 auf b01).
- **Tor gegen g1-b58** (A = g1-b58): s1 H0 nach 75 Paaren, 69 : 81, Margin b26 +0,59, SE 1,76, z +0,33; s2 H0 nach
  130 Paaren, 131 : 129, +0,12, SE 1,55, z +0,08. **Fortschrittsmarke Tessa** (A = b26): s1 H0 nach 40 Paaren,
  33 : 47, Tessa +2,51, SE 0,87, z +2,89; s2 Deckel 50 Paare, 46 : 54, Tessa +3,34, SE 2,66, z +1,26.
- **Sechs Kennzahlen** (je Partie; `arena_columns_*_g2-b26sN_*.json`, `plate_points_*`), 2x2 s1, A = b25s1 / B = b26s1:
  Reihenfuellung 17,98 / 18,05, volle Zeilen 0,136 / 0,145; Spalten max. Hoehe 5,54 / 5,72, >= 4: 2,34 / 2,25,
  >= 3: 3,38 / 3,32; Strafleiste 10,77 / 9,65 (A minus B +1,13 [-0,50; +2,76]); Plattenpunkte A minus B
  -1,15 [-2,21; -0,10]; Punkte 51,91 / 55,63; Margin -3,72 / +3,72. 2x2 s2: beide Seiten gleich bis auf Rundung
  (Punkte 53,68 / 53,61, Strafleiste 10,30 / 10,31). Tor: b26 mit mehr Strafleiste (g1-b58 minus b26 s1
  -2,41 [-3,59; -1,22], s2 -1,28 [-2,28; -0,28]) und in s1 mehr Plattenpunkten (-1,69 [-2,85; -0,54]), Muster wie
  g2-b25.
- Laufzeit (Wanduhr, 14 Threads): 2x2 s1 621 s (5,64 s je Partie), Nachspiel 2.287 s (5,72 s je Partie), s2 2.258 s; Tor 850 s / 1.487 s; Tessa 659 s / 806 s.

