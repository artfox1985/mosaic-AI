<!-- STATUS: ENTSCHIEDEN | Frage: Streuen zwei Trainings-Seeds desselben Arms in der Arena mehr, als das Blockrauschen erklaert, und halten die gepoolten Verdikte der Entity-Arenen einen Standardfehler mit Seed-Anteil aus? | Beleg: g2 (26 Arenen, par.2): Ueberstreuung fast ganz aus EINER Arena, tau^2 0,07 bis 0,69. g4 (11 Trainingszellen, par.7): tau^2 0,82, ohne g4-b08 0,45; Linien-Teile und g4-b20 laegen mit Seed-Anteil bei z 1,8 bis 2,0. Suchknoepfe streuen nicht (k = 4). Regel par.6 bleibt: 2 <= abs(z) < 3 nach zwei Seeds ist "knapp". Seed-Duelle g2-b87: kein messbarer Unterschied (par.5). -->
<!-- OFFEN: keine -->
# Streuung zwischen Trainings-Seeds in den Entity-Arenen

## par.0 Herkunft

Sonde `tools/probes/arena_seed_variance.py`, gebaut von der zweiten Maschine (Bestandsaufnahme
`tools/chains/entity_path_to_2000_report.md` Abschnitt 5b), am 2026-12-10 auf Nutzer-Anweisung von der Freigabe
geholt und auf der Hauptmaschine gelaufen (Nutzer: *"lass sie parallel laufen"*, neben dem Self-Play der
Kalibrierungs-Sitzung; Laufzeit 27,6 s Wanduhr, reine Auswertung). Registriert auf Nutzer-Anweisung
(*"Ja, registrieren"*), NACH dem Lauf: dies ist eine Nachmessung an vorhandenen Artefakten, keine
vorregistrierte Messung.

**Was gemessen wird und was nicht:** die Zufallselemente des Spiels (Wertungsplatten, Ziehungen, Wuerfel) stecken
im Blockrauschen, das jede Arena schon fuehrt (Block-SD im Mittel 6,01 Punkte je Partie). Hier geht es um etwas
anderes: ob zwei Netze, die mit demselben Rezept und nur anderem Trainings-Seed entstanden sind, in der Arena
systematisch verschieden abschneiden. Diese Streuung zwischen Seeds (tau^2) fehlt im Standardfehler, den
`tools/probes/towers_arena_block_summary.py` rechnet: der poolt die Bloecke beider Seeds, als stammten sie aus
EINEM Netz.

## par.1 Methode (Sonde, gelesen)

Je Arena mit beiden Seeds (Artefakte mit `per_pair_scores`, mindestens 200 Paare, Dateiname mit Seed 1 und 2):
Margin B minus A je Partie auf Blockebene (5 Paare), je Seed Mittel und SE; d = Seed 1 minus Seed 2,
SE_d = Wurzel aus SE1^2 + SE2^2, z_d = d / SE_d. Ohne Seed-Streuung ist z_d standardnormal, die Summe der z_d^2
also chi^2 mit k Freiheitsgraden. Momentenschaetzung je Arena (d^2 - SE_d^2) / 2, gemittelt = tau^2.
Seeds ueber 2 zaehlt die Sonde nicht (t18 fehlt). Grundmenge: Arenen; Einheit: Punkte Margin je Partie.

## par.2 Ergebnis

Ausgabe der Sonde, k = 26 Arenen (je Seed 40 Bloecke = 200 Paare): Summe z_d^2 = 46,3 (Erwartung 26), 3 von 26 mit
|z_d| > 1,96 (w4 -4,08, t9 -2,39, t17 -2,21), tau^2 = 0,69 (tau 0,83 Punkte je Partie), mittlere Block-SD 6,01.

Teilmengen, vom Koordinator aus der Tabelle der Sonde nachgerechnet (Skript im Scratchpad, nicht im Baum):

| Teilmenge | k | Summe z_d^2 | tau^2 |
|---|---|---|---|
| alle | 26 | 46,4 | 0,695 |
| ohne w4 | 25 | 29,7 | 0,072 |
| nur `towers_a1_*` | 15 | 21,6 | 0,276 |
| `towers_a1_*` gegen g2-b28 (Bauform der Programm-Arenen) | 14 | 21,3 | 0,342 |

**Lesung (Koordinator):** die Ueberstreuung haengt fast ganz an EINER Arena, w4 (Wert-Tausch g2-b35 p2row ep1
gegen g2-b38 ep2: Seed 1 -5,40, Seed 2 +0,48). Ohne sie liegt die Summe bei 29,7 gegen 25 erwartet, also im
Rahmen. In der Bauform der Programm-Arenen (k = 14) ist sie 21,3 gegen 14 (Ueberschlag des Koordinators: chi^2 mit
14 Freiheitsgraden hat SD 5,3, das sind rund 1,4 SD, nicht signifikant). Die Seed-Streuung ist damit klein, aber
nicht sicher null; ihre Schaetzung haengt stark davon ab, welche Arenen man mittelt.

**Einschraenkungen:** in 14 der 26 Arenen ist Seite A dasselbe g2-b28s1 bzw. g2-b28s2; die d sind darum nicht
unabhaengig, und ein Teil davon kann am Seed von g2-b28 liegen statt am Arm. Die Momentenschaetzung kann negativ
werden und hat bei k = 14 einen grossen Fehler (nicht gerechnet).

## par.3 Verdikte seit t5 mit Seed-Anteil nachgerechnet

SE = Wurzel aus SE_block^2 + tau^2 / S (S = Zahl der Seeds), Mittel unveraendert. Vom Koordinator an den
Artefakten `towers_a1_<Tag>_s<N>_*fixed200.json` gerechnet; die Spalte SE_block reproduziert die registrierten
Werte. Einheit Punkte je Partie, n = 80 Bloecke (t17 + t18: 120).

| Arena | Arm | Mittel | z registriert | z bei tau^2 0,07 | z bei tau^2 0,34 | z bei tau^2 0,69 |
|---|---|---|---|---|---|---|
| t5 | A1 gegen ohne (g2-b53 / g2-b38) | +1,52 | **+2,28** traegt | +2,20 | +1,94 | +1,71 |
| t6 | g2-b67 | -1,52 | **-2,44** verliert | -2,33 | -2,03 | -1,77 |
| t7 | g2-b68 | +0,87 | +1,21 | +1,17 | +1,05 | +0,94 |
| t9 | g2-b72 | -1,69 | **-2,41** verliert | -2,33 | -2,08 | -1,85 |
| t10 | g2-b73 | +0,40 | +0,56 | +0,54 | +0,49 | +0,44 |
| t11 | g2-b74 | -0,51 | -0,85 | -0,81 | -0,70 | -0,61 |
| t12 | g2-b75 | -1,05 | -1,79 | -1,70 | -1,46 | -1,26 |
| t13 | g2-b76 | -1,13 | **-2,11** verliert | -1,99 | -1,67 | -1,42 |
| t15 | g2-b84 | -0,10 | -0,16 | -0,15 | -0,13 | -0,11 |
| t16 | g2-b85 | +0,08 | +0,10 | +0,09 | +0,09 | +0,08 |
| t17 | g2-b87 (2 Seeds) | +1,34 | **+2,39** traegt | +2,27 | +1,92 | +1,65 |
| t17 + t18 | g2-b87 (3 Seeds) | +1,62 | **+3,34** traegt | +3,19 | **+2,74** | +2,37 |

**Lesung:** ohne w4 (tau^2 0,07) bleiben alle registrierten Urteile bestehen, nur t13 rutscht auf -1,99. Mit dem
Wert der eigenen Bauform (0,34) halten g2-b87 ueber drei Seeds (z 2,74), t6 und t9 knapp; t5 (A1 traegt), t13
(g2-b76 verliert) und t17 allein fallen unter die Schwelle. Mit 0,69 haelt nur g2-b87 ueber drei Seeds. Die
Entscheidung fuer g2-b87 als neue Blockform (`PREREG_entity_round_result_heads.md` par.12) steht in allen drei
Lesungen; die Urteile zu t5 und t13 haengen davon ab, welchen Seed-Anteil man annimmt.

## par.4 Offen (Nutzer-Entscheid; ENTSCHIEDEN 2026-12-23, siehe par.6)

- Ob die Entscheidungsregel der Arenen (gepoolt ueber Bloecke, z >= 2 / <= -2) einen Seed-Anteil bekommt, und
  welchen Wert (ein Tor zu aendern ist zu registrieren, bevor es wirkt). Bis dahin gelten die registrierten
  Verdikte; diese Prereg haengt jedem betroffenen Urteil die Spalte "mit Seed-Anteil" an, sie ersetzt keines.
- Planungsgroesse laut Sonde (mit tau^2 0,69): 2 Seeds x 40 Bloecke SE 0,89, 4 x 20 SE 0,79, 8 x 10 SE 0,73; bei
  kleinerem tau^2 schrumpft der Vorteil vieler Seeds entsprechend (nicht nachgerechnet).
- Die Sonde zaehlt Seed 3 nicht und schaetzt tau^2 ueber sehr verschiedene Arenen; eine Schaetzung nur ueber die
  Bauform, mit Seite A je Seed als Block, waere die naechste Verfeinerung (nicht gebaut).

## par.5 Zwei Seeds desselben Rezepts direkt gegeneinander (registriert 2026-12-14, VOR dem Lauf)

Nutzer 2026-12-14: *"miss zwei seeds desselben rezepts direkt gegeneinander"*. par.2 misst, wie stark ein
ARMUNTERSCHIED zwischen Seeds schwankt (tau^2); wie weit zwei Netze AUS DEMSELBEN REZEPT in der Spielstaerke
auseinanderliegen, ist nirgends direkt gemessen. Diese Zahl entscheidet, ob die Auswahl des besten Seeds ein Hebel
ist und wie viele Seeds eine Zelle braucht.

- **Vorgaenger (Nutzer-Hinweis 2026-12-14, nachgelesen): Seeds wurden bisher nur UEBER EINE GEMEINSAME REFERENZ
  verglichen, nie direkt.**
  - g1: der Erzeuger von g2 wurde zwischen zwei Seeds nach "Margin B-A je Seed" gegen g1-b54 gewaehlt: g1-b58
    +2,18 [-1,60; +5,95] (45 Paare), g1-b57 -0,37 [-4,43; +3,70] (60 Paare), SPRT-Abbruch, die Intervalle
    ueberlappen (`PREREG_entity_search_generations.md`, ERGEBNIS 2026-12-02).
  - g2: g2-b87s1 bis s3 je gegen den eigenen g2-b28sN +0,13 / +2,55 / +2,17; die Wahl des g3-Erzeugers hat das
    ausdruecklich NICHT als Seed-Vergleich gelesen und beide Seeds je zur Haelfte genommen
    (`PREREG_entity_g3_window.md` par.11 E, Entscheid 2026-12-10).
  - Die indirekte Lesung traegt zwei Arena-Fehler und eine Referenz, die je Seed eine andere ist (g2-b28sN);
    das direkte Duell hat einen Fehler und keine Referenz.
- **Paar:** A = g2-b87s1, B = g2-b87s2 (zuletzt bestaetigte Blockform, `PREREG_entity_round_result_heads.md` par.12;
  drei Seeds vorhanden). Modelle `models/alphazero_g2-b87sN_leafeu.onnx`, Specs `models/g2-b87sN.spec.json` (beide
  inhaltlich gleich, geprueft per diff).
- **Bauform = Arena t17** (Kette `entity_g2_towers_a1_arena.ps1`, Git-Historie; Artefakt-Felder von t17 gelesen):
  `tools/paired_gating.py`, 200 Paare = 400 Partien feste Laenge (`--fixed-length`), @400, c_puct 1,5,
  `--block-size 5`, `--h1 0.65`, `--seed 20263101`, `--threads 14`, `--board-calls sequential`, `--log-games`,
  `--no-promote-winner`, `MOSAIC_ENTITY_NATIVE=1`. Artefakt
  `evaluations/artifacts/seed_duel_g2-b87s1_vs_g2-b87s2_s20263101_fixed200.json`.
- **Kennzahl:** Margin B minus A in Punkten je Partie, Mittel ueber 40 Blockmittel, SE, z; dazu je Runde
  (`arena_round_breakdown.py`) und die sechs Standard-Kennzahlen.
- **Lesung (vor dem Lauf festgelegt):**
  - |z| < 2: kein messbarer Staerkeunterschied zwischen den Seeds bei dieser Aufloesung; berichtet wird das
    95-%-Intervall von d.
  - |z| >= 2: die Seeds sind verschieden stark. |d| wird gegen die registrierten Armwirkungen gelegt (t6 -1,52,
    t9 -1,69, g2-b87 +1,62, par.3).
  - Ein einzelnes Seed-Paar ist EINE Ziehung: die Streuung der Seed-Staerke laesst sich daraus nur als
    Groessenordnung lesen (sigma_seed ungefaehr |d| / Wurzel 2, HERLEITUNG). Ein zweites oder drittes Duell (s1-s3,
    s2-s3) ist Nutzer-Entscheid nach diesem Lauf.
- **Kosten (HERLEITUNG):** t17 Seed 1 lief 2.287 s fuer 400 Partien (5,7 s je Partie, `laufzeit` im Artefakt).

### par.5 ERGEBNIS (2026-12-14)

Artefakt `evaluations/artifacts/seed_duel_g2-b87s1_vs_g2-b87s2_s20263101_fixed200.json`, dazu `seed_duel_g2-b87_rounds.json`,
`_columns.json`, `_plate_points.json`. n 200 Paare = 400 Partien in 40 Bloecken zu 5 Paaren, Grundmenge Partien, Einheit
Punkte je Partie, Margin B (s2) minus A (s1). Laufzeit 3.089 s Wanduhr, 14.262 s CPU, 14 Threads, 7,72 s je Partie
(Maschine sonst frei, eine Parallelsitzung las nur Artefakte).

| Groesse | A = g2-b87s1 | B = g2-b87s2 | B minus A |
| --- | --- | --- | --- |
| Siege | 200 | 200 | 0 (Doppelsiege 48 : 48, geteilt 104) |
| eigene Punkte | 57,81 | 57,82 | **Margin +0,01, SE 0,88, z +0,01, 95 % [-1,71; +1,73]** (40 Blockmittel) |
| Strafleiste (Punkte) | 9,27 | 8,71 | -0,56 [-1,39; +0,27] |
| volle Spalten je Partie | 0,905 | 0,973 | +0,07 (je Seite SE rund 0,07) |
| Spalten >= 4 je Partie | 2,37 | 2,33 | -0,04 |
| lange Reihen (4-6) je Partie | 3,06 | 3,12 | +0,06 |
| Endwertung Platten | | | -0,08 (z -0,17) |

- **Lesung nach der Regel (|z| < 2):** kein messbarer Staerkeunterschied zwischen den beiden Seeds. Blockstreuung
  5,55 Punkte (registriert in par.2: 6,01).
- **Was das Intervall NICHT ausschliesst:** Seed-Abstaende bis rund 1,7 Punkte je Partie, also in der Groesse der
  registrierten Armwirkungen (t6 -1,52, t9 -1,69, g2-b87 +1,62). Die Groessenordnung sigma_seed aus EINER Ziehung
  (HERLEITUNG, |d| / Wurzel 2) ist hier rund 0 und traegt nichts ueber die Obergrenze hinaus.
- **Gegen die indirekte Lesung:** ueber die eigenen Referenzen lagen die Seeds +0,13 (s1) und +2,55 (s2) gegen ihr
  g2-b28sN, also scheinbar 2,4 Punkte auseinander; direkt sind es +0,01. Die Differenz liegt innerhalb der Fehler der
  beiden indirekten Arenen (je SE rund 0,9) und der unterschiedlichen Referenzen. Die Seed-Wahl des g3-Erzeugers
  (beide je zur Haelfte, `PREREG_entity_g3_window.md` par.11 E) ist damit gestuetzt.
- **Je Runde (40 Bloecke, B minus A):** kumulierte Margin nach keiner Runde signifikant (z -0,84 / +1,26 / -0,64 /
  -1,08 / +0,11). R2: B nimmt seltener den Startspielerstein (-0,20, z -4,53) und zahlt weniger Rundenstrafe
  (-0,75, z -4,40), legt dafuer weniger Steine im Tiling (-0,19, z -2,66). R1: B zieht seltener in Reihe 4-6
  (-0,22, z -3,68). Ueber die ganze Partie: B weniger Zuege in Reihe 4-6 (-0,31, z -2,74) und direkt auf die
  Strafleiste (-0,18, z -2,17). Stil-Unterschiede bei gleicher Staerke; 36 Zellen, ohne Mehrfachkorrektur gelesen.
- **Punkte je Wertungsplatte (gepaart, A minus B):** einzig "Mehrfarbige Felder" +1,71 [+0,52; +2,89] (61 Paare);
  die uebrigen sieben Kriterien schliessen 0 ein. Bei acht Kriterien ist ein Treffer mit 95-%-Intervall im Rahmen
  des Zufalls (HERLEITUNG).
- **Folge:** ob ein zweites Duell (s1-s3 oder s2-s3) laufen soll, entscheidet der Nutzer (Lesung oben).

## par.5b Zweites Duell: g2-b87s1 gegen g2-b87s3 (registriert 2026-12-14, VOR dem Lauf)

Nutzer 2026-12-14: *"Ja, s1 gegen s3"*. Bauform, Kennzahl und Lesung wie par.5; Abweichungen:

- **Paar:** A = g2-b87s1, B = g2-b87s3 (`models/alphazero_g2-b87s3_leafeu.onnx`, SHA-256-Anfang `527dee951f96deb6`,
  gleich dem Stand von t18 laut `tools/chains/entity_g2_b87_seed3_report.md`).
- **Spec B:** `models/g2-b87s3.spec.json` liegt nicht mehr im Baum (nie getrackt). Laut Seed-3-Bericht war sie
  bytegleich mit `g2-b28s3.spec.json` (Hash `9795128a7ec0c35f`); `models/g2-b87s1.spec.json` hat am 2026-12-14
  denselben Hash. Beide Seiten spielen darum mit `models/g2-b87s1.spec.json`; die Spec von B ist inhaltlich die
  von t18.
- **Arena-Seed:** wieder 20263101. A spielt damit dieselben Startbedingungen wie in par.5; die beiden Duelle teilen
  sich die Seite A und sind darum nicht unabhaengig (HERLEITUNG: der Rest der Stochastik kommt aus der Suche).
- **Zusatzlesung:** zusammen mit par.5 sind zwei Seed-Abstaende direkt gemessen (s2 minus s1, s3 minus s1); ihre
  Differenz (s3 minus s2) ist abgeleitet, nicht gespielt.
- Artefakt `evaluations/artifacts/seed_duel_g2-b87s1_vs_g2-b87s3_s20263101_fixed200.json`.

### par.5b ERGEBNIS (2026-12-15)

Artefakt `evaluations/artifacts/seed_duel_g2-b87s1_vs_g2-b87s3_s20263101_fixed200.json`, dazu
`seed_duel_g2-b87s1_vs_s3_rounds.json`, `_columns.json`, `_plate_points.json`. n 200 Paare = 400 Partien in 40 Bloecken
zu 5 Paaren, Grundmenge Partien, Einheit Punkte je Partie, Margin B (s3) minus A (s1). Laufzeit GEBREMST: 4.366 s
Wanduhr in zwei Segmenten (Bloecke 1-21 2.189 s neben einem GPU-Training; nach Unterbrechung per `--resume` Bloecke
22-40 2.177 s neben dem Training g3-b14 und einer SR5-Sonde), 19.365 s CPU, 14 Threads, 10,91 s je Partie. Der
Wiederanlauf hat das LLR aus den 105 uebernommenen Paaren neu gerechnet und gleich dem gespeicherten gefunden.

| Groesse | A = g2-b87s1 | B = g2-b87s3 | B minus A |
| --- | --- | --- | --- |
| Siege | 199 | 201 | +2 (Doppelsiege 42 : 43, geteilt 115) |
| eigene Punkte | 56,90 | 57,65 | **Margin +0,75, SE 0,98, z +0,76, 95 % [-1,18; +2,68]** (40 Blockmittel) |
| Strafleiste (Punkte) | 10,12 | 8,59 | -1,54 [-2,26; -0,82] |
| volle Spalten je Partie | 0,943 | 0,970 | +0,03 (je Seite SE rund 0,07) |
| Spalten >= 4 je Partie | 2,40 | 2,31 | -0,09 |
| lange Reihen (4-6) je Partie | 3,10 | 3,09 | -0,01 |
| Endwertung Platten | | | -0,40 (z -1,13) |

- **Lesung nach der Regel (|z| < 2):** kein messbarer Staerkeunterschied zwischen s1 und s3. Blockstreuung 6,22
  Punkte (par.5: 5,55; par.2: 6,01).
- **Was das Intervall NICHT ausschliesst:** Seed-Abstaende bis rund 2,7 Punkte je Partie zugunsten von s3 oder 1,2
  zugunsten von s1.
- **Indirekt gegen direkt:** gegen das eigene g2-b28sN lagen s1 +0,13 und s3 +2,17 (par.5), scheinbar 2,0 Punkte
  auseinander; direkt sind es +0,75. Wie in par.5 bleibt der indirekte Abstand innerhalb der Fehler zweier Arenen.
- **Abgeleitet s3 minus s2 (HERLEITUNG, nicht gespielt):** +0,75 - 0,01 = +0,74. Die beiden Duelle teilen Seite A
  und Arena-Seed; ein Standardfehler dafuer wird nicht angegeben.
- **Je Runde (40 Bloecke, B minus A):** kumulierte Margin nach R1 +0,31 (z +2,40), danach keine Runde signifikant
  (z +1,77 / +1,24 / +1,94 / +1,33). Ueber die ganze Partie zahlt B weniger Rundenstrafe (-2,68, z -7,13), nimmt
  seltener den Startspielerstein (-0,57, z -5,34), zahlt weniger auf der Strafleiste (-1,54 Punkte, z -4,25; `floor_per_round` zaehlt Punkte ohne Startspielerstein, round_end.rs:447-452) und
  zahlt weniger fuer gezogene Kuppelplatten (-0,70, z -4,77); dafuer legt es weniger Steine im Tiling (-0,40, z -4,02)
  und holt weniger Tiling-Punkte (-2,12, z -2,73). Dieselbe Stilrichtung wie s2 in par.5 (seltener Startspielerstein,
  weniger Strafe, weniger gelegt), hier deutlicher; die Bilanz bleibt nahe null. 36 Zellen, ohne Mehrfachkorrektur.
- **Punkte je Wertungsplatte (gepaart, A minus B):** "Mehrfarbige Felder" +1,38 [+0,31; +2,45] (61 Paare) und
  "Diagonale Reihen" +0,48 [+0,08; +0,87] (84 Paare); die uebrigen sechs schliessen 0 ein. "Mehrfarbige Felder" lag
  in par.5 mit +1,71 in derselben Richtung. Weil beide Duelle Seite A und Arena-Seed teilen, ist das KEINE
  unabhaengige Wiederholung (HERLEITUNG): es kann eine Eigenheit von s1 sein oder an den gemeinsamen Startbedingungen
  haengen.
- **Gesamtlesung par.5 und par.5b:** zwei direkte Seed-Abstaende desselben Rezepts, +0,01 und +0,75, beide ohne
  messbaren Unterschied. Die indirekten Lesungen (2,4 und 2,0 Punkte) haben die Seed-Abstaende in beiden Faellen
  ueberzeichnet. Abstaende in der Groesse der Armwirkungen (rund 1,5 bis 1,7) sind mit n 200 Paaren je Duell weiter
  nicht ausgeschlossen.

## par.6 Entscheid: dritter Seed bei knappem Ergebnis (Nutzer 2026-12-23: *"Ja, eintragen"*)

Ein Seed-Anteil im Standardfehler wird NICHT eingefuehrt: sein Wert haengt an der Auswahl der Arenen (tau^2 0,07 bis 0,69,
par.2) und waere damit eine unsichere Zahl in jedem Urteil. Stattdessen eine Handlungsregel; ihr Wortlaut steht in
`docs/working_rules.md`, Abschnitt "Dritter Seed bei knappem Ergebnis".

- **Regel:** ein Trainings-Arm mit gepooltem z ueber zwei Seeds (80 Bloecke) von 2 <= |z| < 3 gilt als KNAPP und ist noch kein
  Urteil. Ein dritter Trainings-Seed laeuft nur nach Rueckfrage (naechster Punkt); gepoolt ueber drei Seeds (120 Bloecke) gilt
  dann die alte Schwelle |z| >= 2.
  Unter 2 bleibt es bei "kein Unterschied nachgewiesen", ab 3 gilt das Urteil sofort.
- **Praezisiert am selben Tag (Nutzer):** *"3 seed immer nach rückfrage mit dem nutze unter berücksichtigung ist es die
  rechenzeit wert, gibt es etwas besseres was wir mit der rechenzeit machen können"*; Grund: *"wie wir gesehen haben sind die
  generationen unsere größten treiber"*. Also kein Automatismus; ohne dritten Seed bleibt "knapp" stehen und der Nutzer
  entscheidet ueber die Uebernahme.
- **Woher die 3 kommt:** Setzung des Koordinators, nicht gemessen. Einordnung an par.3: alle fuenf nach zwei Seeds
  registrierten Urteile mit |z| zwischen 2 und 3 (t5, t6, t9, t13, t17) laegen in diesem Bereich; t17 ist damals mit einem
  dritten Seed nachgespielt worden und hielt (t17 + t18, z +3,34).
- **Geltung:** ab jetzt, NICHT rueckwirkend; die registrierten Verdikte bleiben. Nicht fuer Arenen, in denen beide Seiten
  dasselbe Netz spielen (Suchknoepfe), und nicht fuer Kontraste mit eigener bestaetigter Leseregel.
- **Kosten:** ein Training und eine Arena je Fall.

## par.7 Nachmessung an den g4-Zellen (2026-12-27, Nutzer: *"dann lass es nachmessen"*)

Anlass: der Lagebericht g4 (`tools/chains/entity_gap_report_g4.md` Abschnitt 6) hatte die Seed-Streuung der g4-Zellen grob auf
tau 0,7 geschaetzt und die knappen Verdikte daran gehaengt. Nachmessung an vorhandenen Artefakten, NACH den Laeufen, nicht
vorregistriert. Keine neue Partie; die sechs Standard-Kennzahlen entfallen darum (ausgewertet wird nur die Margin je Arena).

**Sonde erweitert** (`tools/probes/arena_seed_variance.py`): `--name-pattern` (Regex auf den Dateinamen, Standard wie bisher),
`--neutralize-run-tag` (die Seeds einer g4-Zelle tragen verschiedene Laufnummern, t122 / t123), Likelihood-Schaetzung mit
Profil-Intervall (Modell d ~ N(0, SE_d^2 + 2 tau^2)), Kennwerte ohne die Arena mit dem groessten |z_d|, Gruppen mit gemeinsamer
Seite, gepooltes z je Arena mit Seed-Anteil, `--out`. Gegenprobe: der Standardaufruf gibt heute k = 27 und Summe z_d^2 46,9; die
27. Arena ist t19 (g2-b87 gegen g2-b16, z_d -0,76, nach dem 2026-12-10 entstanden), ohne sie 46,3 wie in par.2 (HERLEITUNG:
46,9 minus 0,76^2). Ohne w4: k = 26, Summe 30,3, tau^2 0,06 (par.2: 29,7 und 0,072 bei k = 25).

**Grundmenge und Einheit:** die 11 Trainingszellen von g4 mit beiden Seeds (g4-b01, b02, b08, b10 bis b13, b15, b18, b19, b20), je
Seed 200 Paare = 40 Bloecke, zusammen 22 Arenen und 8.800 Partien. Einheit Punkte Margin je Partie, hier als Kandidat minus
Bezug geschrieben (die Sonde druckt B minus A, in diesen Dateien also Bezug minus Kandidat). Aufruf:
`python tools/probes/arena_seed_variance.py evaluations/artifacts --name-pattern "^g4_b\d+_t\d+_" --neutralize-run-tag`.
Artefakt `evaluations/artifacts/arena_seed_variance_g4_cells.json` (Laufzeit 4,4 s Wanduhr, 1 Thread, neben einem Training und
einer Arena, fuer die Zahlen ohne Belang).

| Zelle | Seed 1 (SE) | Seed 2 (SE) | d | z_d | gepoolt | z bei tau^2 0 | z bei 0,82 | z bei 0,96 |
|---|---|---|---|---|---|---|---|---|
| g4-b01 gegen g3-b31 | +11,33 (0,83) | +12,89 (1,00) | -1,56 | -1,20 | +12,11 | +18,63 | +13,25 | +12,75 |
| g4-b02 gegen g4-b01 | +1,22 (0,87) | +0,57 (1,02) | +0,65 | +0,48 | +0,89 | +1,33 | +0,96 | +0,93 |
| g4-b08 gegen g4-b01 | +4,33 (0,76) | +1,14 (0,73) | +3,19 | **+3,03** | +2,73 | +5,18 | +3,29 | +3,14 |
| g4-b10 gegen g4-b19 | +0,49 (1,01) | -2,06 (0,80) | +2,56 | **+1,99** | -0,79 | -1,22 | -0,86 | -0,83 |
| g4-b11 gegen g4-b19 | +1,11 (0,74) | -0,21 (0,88) | +1,33 | +1,15 | +0,45 | +0,78 | +0,52 | +0,50 |
| g4-b12 gegen g4-b19 | +0,77 (0,89) | +0,00 (0,84) | +0,76 | +0,62 | +0,38 | +0,63 | +0,43 | +0,42 |
| g4-b13 gegen g4-b19 | +0,14 (0,84) | -1,55 (0,86) | +1,69 | +1,40 | -0,71 | -1,17 | -0,80 | -0,77 |
| g4-b15 gegen g4-b16 | -1,22 (0,99) | +1,47 (0,93) | -2,68 | **-1,97** | +0,12 | +0,18 | +0,13 | +0,13 |
| g4-b18 gegen g4-b08 | +0,37 (1,07) | +0,52 (0,98) | -0,15 | -0,11 | +0,45 | +0,62 | +0,46 | +0,45 |
| g4-b19 gegen g4-b01 | +2,22 (0,79) | +1,12 (0,93) | +1,10 | +0,90 | +1,67 | +2,73 | +1,89 | +1,81 |
| g4-b20 gegen g4-b19 | +1,10 (1,05) | +2,85 (1,02) | -1,75 | -1,19 | +1,98 | +2,70 | +2,03 | +1,96 |

Die Spalte "z bei tau^2 0" rechnet mit dem SE innerhalb der Seeds; die registrierten z poolen 80 Bloecke als eine Stichprobe und
liegen darum leicht tiefer, wo die Seeds auseinanderliegen (g4-b08: registriert +4,9, `PREREG_entity_g4_experiment_plan.md`
par.12l).

**Kennwerte (Ausgabe der Sonde):**

- Summe z_d^2 = 24,6 bei 11 erwartet (chi^2 mit 11 Freiheitsgraden, p 0,010); 3 von 11 mit |z_d| > 1,96 (g4-b08, b10, b15).
- tau^2 nach Momenten 0,82 (tau 0,91 Punkte je Partie), nach Likelihood 0,96 mit Profil-Intervall 95 % [0,09; 3,74], als tau
  [0,30; 1,93]. Likelihood-Quotient gegen tau^2 = 0: 5,39 (Schwelle 3,84).
- Ohne g4-b08: k = 10, Summe 15,4 (p 0,117), tau^2 0,45 (tau 0,67). Knapp die Haelfte der geschaetzten Streuung haengt also
  an EINER Zelle, wie in g2 an w4; der Rest liegt ueber der Erwartung, ist fuer sich aber nicht signifikant.
- Mittlere Block-SD 5,70. SE einer Zelle mit 2 Seeds zu 40 Bloecken: 0,91 mit tau^2 0,82, davon die Haelfte Seed-Anteil; bei
  gleicher Partienzahl 4 Seeds zu 20 Bloecken 0,78, 8 Seeds zu 10 Bloecken 0,71.

**Gemeinsamer Bezug (die d sind nicht unabhaengig, p 0,010 ist darum ein Nennwert):**

| Bezug | Zellen | Mittel der d (SE, z) | Varianz der d gegen Rauschen | tau^2 des Arms |
|---|---|---|---|---|
| g4-b01 | b02, b08, b19 | +1,65 (0,70, z +2,35) | 1,85 gegen 1,47 | 0,19 |
| g4-b19 | b10 bis b13, b20 | +0,92 (0,57, z +1,61) | 2,64 gegen 1,61 | 0,52 |

Alle drei Arme gegen g4-b01 gewinnen bei Seed 1 mehr als bei Seed 2. Ein Teil der Streuung kann darum am Seed-Abstand des
BEZUGS liegen (g4-b01s2 staerker als s1) statt an den Armen (HERLEITUNG; par.5 hat gezeigt, dass solche indirekten Lesungen
Seed-Abstaende ueberzeichnen, ein direktes Duell von g4-Seeds gibt es nicht). Fuer das Urteil ueber EINE Zelle ist das gleich:
dort zaehlt die Streuung der Differenz Arm minus Bezug, und die misst tau^2.

**Suchknoepfe am selben Netz** (g4_s4, s5, s6 und der W-Check an g3-b31, k = 4, 3.200 Partien; Artefakt
`evaluations/artifacts/arena_seed_variance_g4_knobs.json`): Summe z_d^2 1,1 bei 4 erwartet (p 0,89), tau^2 nach Likelihood 0,00,
obere Grenze 1,80. Kein Hinweis auf Seed-Streuung; die Ausnahme der Suchknoepfe in par.6 ist damit gestuetzt, bei k = 4 aber nicht
eng eingegrenzt.

**Nebenlesung g3** (16 Arenen mit Namen `g3_*fixed200`, Trainingszellen und Suchknoepfe gemischt, kein Artefakt): Summe 24,1 bei 16
(p 0,086), tau^2 0,41, Profil-Intervall [0,00; 1,95].

**Lesung:**

- Es gibt einen Hinweis auf Streuung zwischen den Trainings-Seeds der g4-Zellen (Nennwert p 0,010), er ist aber nicht robust:
  ohne g4-b08 p 0,117, und die d teilen sich Bezugsnetze. Die Groesse ist unsicher (tau 0,3 bis 1,9). Ein fester Seed-Anteil
  im Standardfehler bleibt deshalb eine unsichere Zahl; par.6 gilt unveraendert.
- Die zwei als "knapp" registrierten Verdikte laegen mit Seed-Anteil an der Schwelle 2 oder darunter: Linien-Teile (g4-b19, +1,67)
  bei z 1,8 bis 1,9, Korpus ohne ST mit Linien-Teilen (g4-b20, +1,98) bei z 2,0. Der Korpus ohne ST am alten Wertkopf (g4-b08,
  +2,73) haelt mit z 3,1 bis 3,3 und faellt erst an der oberen Intervallgrenze auf 1,9. Der Generationsschritt (g4-b01) haelt in
  jeder Lesung. Die registrierten Urteile und die Nutzer-Entscheide dazu (`PREREG_entity_g4_experiment_plan.md` par.12g, par.12l,
  par.12r) bleiben; die Stufe "knapp" beschreibt die beiden ersten richtig.
- **Planungsgroesse fuer g5 (HERLEITUNG):** eine Zelle mit 2 Seeds hat SE 0,8 bis 0,9 (tau^2 0,45 bis 0,82) statt 0,64 aus dem
  Blockrauschen allein. Ein Effekt erreicht z 2 ab rund 1,6 bis 1,8 Punkten und z 3 ab rund 2,4 bis 2,7.
- **Nicht gemessen:** der direkte Abstand zweier g4-Seeds desselben Rezepts (par.5 nur an g2-b87); ein dritter Seed in g4.
