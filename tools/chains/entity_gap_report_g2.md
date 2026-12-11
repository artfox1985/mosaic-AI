# Lagebericht g2: Abstand zu Elo 2000 und naechster Hebel (2026-12-10)

Ablauf `/mosaic-generation-gap-report`. Reine Lese- und Auswertearbeit, kein Lauf, kein Build. Nichts hiervon ist
registriert; der Versuchsplan (Abschnitt 6) wird erst ueber `/mosaic-prereg` in `PREREG_entity_g3_window.md`
verbindlich. Vorbericht: `tools/chains/entity_path_to_2000_report.md` (2026-12-09).

**Kurzfassung:**
1. g2-b28 liegt VOR Tessa: +2,69 Punkte je Partie (z 3,81, 800 Partien). Die Zahlenbedingung "Tessa geschlagen"
   ist gepoolt und fuer g2-b28s2 allein erfuellt, fuer g2-b28s1 allein knapp nicht (Abschnitt 1).
2. Der Vorsprung entsteht in Runde 5 und Runde 1; die Runden 2 bis 4 gewinnt Tessa weiter (Abschnitt 2).
3. Der einzige neue, im Spiel belegte Hebel seit dem Vorbericht ist g2-b87 (+1,62 gegen g2-b28), und er wirkt
   in Runde 1 und 2, also im Rueckstands-Posten (Abschnitt 3).
4. Bis 2000 fehlen rund 300 Elo; bei unveraendertem Generationsschritt 4 bis 8 Generationen (HERLEITUNG,
   Abschnitt 4).
5. Vorschlag g3: 8 Trainings-Laeufe (4 Faktoren) plus 8 Such-Laeufe (4 Faktoren), zusammen 16 (Abschnitt 6).

## 0. Pruefstand

- **Selbst nachgerechnet in dieser Sitzung** (aus den Artefakten unter `evaluations/artifacts/`): alle Zahlen in
  Abschnitt 1 und 2, die Tessa-Marken der Tabelle in Abschnitt 4, g2-b87 gegen g2-b28.
- **An der Prereg-Stelle gelesen, nicht nachgerechnet:** alles mit Fundstelle in Abschnitt 3 und 5.
- **HERLEITUNG:** Elo-Umrechnungen, Abschnitt 4, Fallzahlen und Kosten in Abschnitt 6.
- Seed-Streuung: `tools/probes/arena_seed_variance.py` ist auf der Hauptmaschine gelaufen und registriert
  (`PREREG_arena_seed_variance.md`, Kopf und par.2 gelesen): k = 26 Arenen, tau^2 0,69 mit der Arena w4, 0,07 ohne
  sie, 0,34 in der Bauform gegen g2-b28; mittlere Block-SD 6,01. Abschnitt 6 rechnet mit tau^2 0,36.

## 1. Abstand

**Champion:** Tessa = `v35-b16_brierbest`, Elo 1660 [1607; 1713], Leitersegment 2 (`evaluations/STATUS.md:675`).
2000 liegt 340 Leiter-Elo darueber.

**Tessa-Marke g2-b28** (`paired_g2-b28s{1,2}_vs_tessa_live_s202628{1,2}3_fixed200.json`; je Seed 200 Paare fester
Laenge = 400 Partien = 40 Bloecke zu 5 Paaren, @400, nativ, 14 Threads; Einheit Punkte je Partie, g2-b28 minus
Tessa; z auf Blockebene):

| | Siege | Margin | SE | z Margin | KI 95 % | Siegquote | z Siegquote |
|---|---|---|---|---|---|---|---|
| g2-b28s1 | 223 : 177 | +2,58 | 1,05 | 2,46 | [+0,52; +4,65] | 0,5575 | 1,93 |
| g2-b28s2 | 222 : 178 | +2,79 | 0,95 | 2,93 | [+0,92; +4,66] | 0,5550 | 3,02 |
| gepoolt, 80 Bloecke | 445 : 355 | **+2,69** | 0,71 | **3,81** | [+1,31; +4,07] | 0,5562 | **3,25** |

Block-SD der Margin gepoolt 6,31 (Planungsgroesse bisher 5,7). Die Zahlen des Berichts der Zweitmaschine
(`tools/chains/entity_g2_b28_tessa_report.md:24-30`) stimmen; neu ist der Block-z der Siegquote, den die Regeln
verlangen.

**Gegen die Regeln** (`PREREG_entity_search_generations.md:843-851`):
- "Tessa eingeholt" (untere KI-Grenze der Margin ueber -2 UND Block-z der Siegquote ueber -1,96, 400 Partien):
  in beiden Seeds erfuellt.
- "Tessa geschlagen" (Block-z >= +1,96 bei mindestens 400 Partien, dann Promotion): gepoolt erfuellt (3,25),
  fuer g2-b28s2 allein erfuellt (3,02), fuer g2-b28s1 allein nicht (1,93). Vorbehalte: die Seeds sind zwei
  verschiedene Netze (ein Champion ist EIN Modell plus Spec); die Arena lief als Messung ohne Prereg-Verdikt
  (Bericht der Zweitmaschine Z. 4-5); Promotions-Kanten gegen das eingefrorene Artefakt gibt es nicht. Ob daraus
  eine Promotion folgt, ist Nutzer-Entscheid (Abschnitt 8).

**In Elo (HERLEITUNG aus der Siegquote, keine Leiter-Kante, kein Eintrag in `tools/elo_tracker.py`):** 0,556
entspricht rund +39 Elo [+15; +63] gegen Tessa, also rund 1700 mit der zusaetzlichen Unsicherheit von Tessas
eigener Zahl. Abstand zu 2000 damit rund 300 Elo. Rund 15 Elo je Punkt Margin in dieser Gegend (2,69 Punkte ~ 39
Elo; g2-b28 gegen g1-b58: 4,33 Punkte bei 482:318 ~ 72 Elo, `PREREG_entity_g2_window.md:517`).

**g2-b87** (neue Form der Rundenbloecke) liegt +1,62 Punkte je Partie ueber g2-b28 (SE 0,48, z 3,34, 120 Bloecke
aus drei Seeds; je Seed +0,13 / +2,55 / +2,17; nachgerechnet mit `tools/probes/towers_arena_block_summary.py t17
g2-b87 --extra t18:3`). Gegen Tessa ist g2-b87 NICHT gemessen; "rund 1700 plus 24" waere eine Rechnung ueber eine
ungepruefte Transitivitaet und steht hier nicht als Zahl.
NACHTRAG 2026-12-11 (gemessen, nachgerechnet aus `paired_g2-b87s{1,2}_vs_tessa_live_*_fixed200.json`, je Seed 40
Bloecke): g2-b87 gegen `tessa_live` s1 +3,76 (z 3,82), Siegquote 0,580; s2 +0,84 (z 1,00), Siegquote 0,515; gepoolt
+2,31 [+1,00; +3,61] (z 3,46), Siegquote 0,547 [0,514; 0,581] (z 2,74). g2-b28 zum Vergleich: Siegquote 0,557 / 0,555,
gepoolt 0,556 [0,522; 0,590]. Die Transitivitaet traegt NICHT: g2-b87 schlaegt g2-b28 um +1,62, liegt gegen Tessa aber nicht
ueber g2-b28 (+2,69). Rundensaldo gegen Tessa: R1 +1,50 / +1,36, R5 +2,70 / +2,85, R3 -0,72 / -2,24, R4 -0,27 / -1,32
(`arena_rounds_tessa_g2-b87sN_*.json`); Seed 2 verliert R3/R4 und mehr Steine auf der Strafleiste (+1,95 je Brett).

## 2. Zerlegung des Vorsprungs von g2-b28 gegen Tessa

Quelle: `arena_rounds_tessa_*`, `arena_columns_tessa_*`, `plate_points_tessa_*` zu beiden Seeds, n = 400 Partien
je Seed. Vorzeichen hier immer g2-b28 minus Tessa (die Runden-Artefakte fuehren Tessa minus g2-b28).

**Netto je Runde, Punkte je Partie (z):**

| | R1 | R2 | R3 | R4 | R5 | Summe Runden | Endwertung (Platten) | Endstand |
|---|---|---|---|---|---|---|---|---|
| Seed 1 | +0,88 (5,9) | -0,39 (1,1) | -0,91 (3,2) | -0,63 (1,1) | +3,36 (7,3) | +2,31 | +0,27 | +2,58 |
| Seed 2 | +0,84 (7,0) | -1,03 (3,7) | -1,14 (3,3) | -0,27 (0,5) | +3,77 (7,8) | +2,18 | +0,61 | +2,79 |

**Die drei groessten Posten:**
1. **Runde 5: +3,36 / +3,77.** Darin Tiling-Punkte +2,23 / +2,63 (vertikal +1,49 / +1,39, horizontal +0,68 /
   +1,21), Spezialpunkte +1,20 / +1,32, gelegte Steine +0,47 / +0,45 je Partie (z 8,7 / 9,3).
2. **Runden 2 bis 4: -1,93 / -2,44.** Tessa gewinnt die Mitte; signifikant in R3 (beide Seeds) und R2 (Seed 2).
3. **Strafleiste: +1,90 / +2,49 Steine je Partie** bei g2-b28 (z 5,0 / 6,0), Kosten laut Platten-Artefakt
   (`penalty_log`) -0,49 [-1,39; +0,40] / -1,57 [-2,53; -0,61] Punkte je Partie.

**Die sechs Standard-Kennzahlen, je Seite (g2-b28 / Tessa), Mittel je Brett:**

| Kennzahl | Seed 1 | Seed 2 |
|---|---|---|
| Reihen: Fuellung (Summe) / volle Reihen | 18,30 / 17,80; 0,13 / 0,05 | 18,23 / 17,94; 0,14 / 0,07 |
| Reihen: lange Reihen begonnen / vollendet | 4,18 / 4,62; 3,15 / 3,26 | 4,06 / 4,59; 3,12 / 3,23 |
| Spalten: volle / max. Hoehe / >= 4 / >= 3 | 0,95 / 1,04; 5,67 / 5,75; 2,41 / 2,35; 3,40 / 3,27 | 1,00 / 0,98; 5,67 / 5,68; 2,31 / 2,33; 3,38 / 3,24 |
| Strafleiste gesamt (Steine) | 9,11 / 7,21 | 9,62 / 7,13 |
| Eigene Punkte | 59,49 / 56,91 | 59,65 / 56,85 |
| Margin | +2,58 | +2,79 |

**Punkte je Wertungsplatte** (gepaart g2-b28 minus Tessa, Punkte je Partie mit aktivem Kriterium, KI 95 %):
Mehrfarbige Felder **+2,24 [1,43; 3,05] / +1,86 [0,91; 2,82]**; Horizontale Reihen +0,27 [0,08; 0,47] / +0,25
[0,03; 0,48]; Eckplatten -0,69 [-1,36; -0,03] / -0,44 [-1,10; 0,23]; Spezialfelder -0,64 [-1,38; 0,10] / -0,53
[-1,29; 0,23]; Vertikale Reihen -0,55 [-1,62; 0,52] / +0,28 [-0,85; 1,41]; Diagonale, Farbenreiche, Aeussere:
Intervall um 0. Platten gesamt +0,27 [-0,46; 1,01] / +0,61 [-0,20; 1,43].

**Lesart (HERLEITUNG):** g2-b28 baut nicht mehr Spalten als Tessa (volle Spalten gleich); der Vorsprung kommt aus
dem Ende der Partie, nicht aus dem Aufbau. Gemessen am Leitstern (spaltenverstaerkend) ist g2 also kein
Spalten-Fortschritt gegen Tessa.

**Fehlt:** die Verteilung der Zugziele je Reihe ist nicht neu gerechnet (der Bericht der Zweitmaschine nennt
"Tessa zieht in R2/R3 oefter in die Reihen 4 bis 6", `entity_g2_b28_tessa_report.md:47-49`, hier ungeprueft).

## 3. Hebel nach Beleg, den Posten zugeordnet

**Im Spiel belegt (Arena, Punkte je Partie):**

| Hebel | Zahl | Posten | Fundstelle | Vorbehalt |
|---|---|---|---|---|
| g2-b87, Rundenbloecke mit Zielquelle `d` | +1,62, z 3,34, 120 Bloecke | R1 in allen drei Seeds positiv, R2 +2,27 / +1,10 in Seed 2 / 3; R5 in allen drei negativ (-0,70 / -0,51 / -0,31, einzeln n.s.) | `PREREG_entity_round_result_heads.md:612-618` | Seed 1 allein +0,13; nicht gegen Tessa gemessen |
| Spaete Policy plus frueher Wert (g2-b30) | +1,31, z 2,25, 80 Bloecke | nicht je Runde gelesen | `PREREG_entity_g2_actor_critic.md` par.1 (Vorbericht) | zwei Netze je Blatt, 24 bis 26 s je Partie ueber tract |
| Huelle bleibt (ohne Huelle) | -8,57, 13 Bloecke | Spalten | `PREREG_entity_search_knobs.md` par.4f (Vorbericht) | am g1-Erzeuger gemessen |
| Stauchung des Blattwerts (w7) | +3,42, z 4,29 | | `PREREG_entity_value_metric_validation.md` par.8.6 (Vorbericht) | nur am ueberangepassten Tuerme-Stand |

**Im Spiel OHNE Wirkung (seit dem Vorbericht dazugekommen):** Lehrer-Ziel ab dem Brier-Minimum, t15 -0,10
(z -0,16), t16 +0,08 (z 0,10), je 80 Bloecke; Linie g2-b81 bis g2-b86 geschlossen
(`PREREG_entity_brier_minimum_teacher.md:376-377`, `:408`). In allen vier Laeufen war R1 signifikant positiv und
ging danach wieder verloren (ebd. Z. 384-385).

**Nur offline:**
- Datenmenge: Policy *nicht satt*, die letzte Verdopplung bringt +0,0353 / +0,0336 Kreuzentropie auf dem
  Tessa-Val-Satz (n = 220.061 Policy-Zeilen), so viel wie die erste; Wert *offen*
  (`PREREG_entity_g2_dose_curve.md:134`, `:142-155`). Im Spiel ungemessen; g3-b02 ist dafuer registriert
  (`PREREG_entity_g3_window.md` par.4).
- Stauchung an g2-b28 (Methodentest): Steigung R2 0,74 bis 0,84, R3 0,88 bis 0,95, R4 / R5 mit 1 vertraeglich;
  Versatz in jeder Runde -0,03 bis -0,10 (`PREREG_entity_leaf_value_calibration.md:362-375`, `:403-405`). Das
  trifft genau die Runden, die Tessa gewinnt (HERLEITUNG, kein Beleg fuer einen Zusammenhang).
- g2-b07 (Altbestand v34 gegen Erzeuger-Partien getauscht), NACHTRAG 2026-12-10: gelesen, nicht aufloesbar. Brier
  R3 bis R5 auf dem Tessa-Val-Satz, g2-b07 minus g2-b01: +0,0008 [-0,0003; +0,0020] / +0,0002 [-0,0013; +0,0018]
  (n = 178.308 Zeilen; `PREREG_entity_g3_window.md` par.11 A, ERGEBNIS).
- Versatz-Ursache: Zwischenstand fuenf von acht Klassen, die volle Erzeugungs-Einstellung senkt den Versatz auf
  rund ein Viertel bis ein Drittel, keine Einzelklasse traegt; `mirror`, `single`, `valueonly` fehlen
  (`PREREG_entity_leaf_value_calibration.md:595-612`).

**Ungemessen:** Stauchung und Versatz-Korrektur an g2-b28 oder g2-b87 im Spiel (g3 par.9 / par.10; Versatz-Feld
nicht gebaut); Ast W (nicht gebaut, Prereg erwartet H0 oder Minus); Ast U an der Entity-Linie (gebaut, Smoke
offen, g3 par.3); Huellenprofil je Traeger (Ast H, Vorbericht 5a); SR5, ST, S1 bis S4; Form-Ziel aus der Suche
(g3 par.6, Verlust und Cache-Feld offen); Chip-Gedaechtnis in g3 (g3 par.8); nativer Pfad fuer zwei Netze je
Blatt.

**Zuordnung zu den Posten (HERLEITUNG):**
- Posten 2 (R2 bis R4, -1,9 bis -2,4): g2-b87 (belegt, R1 / R2), Stauchung und Versatz (ungemessen). Das ist der
  Posten mit den meisten offenen Hebeln und dem groessten Rest.
- Posten 1 (R5, +3,4 bis +3,8): schon Vorsprung; g2-b87 gibt dort eher etwas ab (Naht R4 / R5 beobachten), SR5
  wuerde ihn ausbauen, ist aber nicht gebaut.
- Posten 3 (Strafleiste, bis -1,6 Punkte): kein registrierter Hebel zielt darauf; `floor_shaping_w` steht in der
  Linie auf 0 (`evaluations/STATUS.md:659`). Kandidat fuer einen Suchknopf-Faktor, nicht vorgeschlagen ohne
  vorherige Lesung, WANN die Steine fallen (je Runde; Artefakt vorhanden, hier nicht gelesen).

## 4. Prognose (HERLEITUNG, keine Messung)

Tessa-Marken der Linie, nachgerechnet aus `paired_*_vs_tessa_live_*.json` (Margin Entity minus Tessa, Punkte je
Partie, Blockebene):

| Stand | Partien | Siege | Margin (SE) | Ende |
|---|---|---|---|---|
| g1k | 40 | 9 : 31 | -11,72 (3,09) | SPRT H0 |
| g2-b01 s1 / s2 | 80 / 100 | 34 : 46 / 42 : 58 | -3,20 (1,40) / -0,55 (2,65) | SPRT H0 |
| g2-b26 s1 / s2 | 80 / 100 | 33 : 47 / 46 : 54 | -2,51 (0,87) / -3,34 (2,66) | SPRT H0 / Deckel |
| g2-b28 s1 / s2 | 400 / 400 | 223 : 177 / 222 : 178 | +2,58 (1,05) / +2,79 (0,95) | feste Laenge |

- **Generationsschritt g1 -> g2, direkt gepaart:** g2-b28 gegen den Erzeuger g1-b58 +4,33 [+3,20; +5,46], 800
  Partien, 482:318 (`PREREG_entity_g2_window.md:517`), rund +72 Elo. Die fruehen Tessa-Marken mit SPRT-Stopp
  (40 bis 100 Partien) taugen nicht als Kurve: sie enden per Bauart am unteren Rand und haben SE bis 3.
- **Rechnung:** fehlend rund 300 Elo (Abschnitt 1). Bei +72 Elo je Generation 4 bis 5 Generationen; beim
  Durchschnittstempo der 2D-Linie v30 -> v34 (rund +40 je Generation, Vorbericht Abschnitt 2) rund 8. Spannweite
  also **4 bis 8 Generationen ab g2**, eher am oberen Ende, weil Schritte ueblicherweise schrumpfen und g1 -> g2
  auch den Sprung von 6.000 auf 26.000 Partien mit Wertziel enthielt.
- **Was die Dosiskurve dazu sagt:** nur die Richtung. Die Policy-Kurve flacht nicht ab, aber es gibt keine
  gemessene Uebersetzung von Kreuzentropie in Punkte; die liefert erst g3-b02 gegen g3-b01.
- **Was die Rechnung kippen wuerde:** (a) g3-b02 traegt im Spiel nicht, dann ist die Datenmenge kein Hebel mehr
  und die Schleife allein reicht nicht; (b) die Leiter oberhalb 1700 haengt an der Kette der Promotions-Kanten,
  das KI waechst mit jeder Kante; (c) Tessa als Messlatte saettigt bei wachsendem Abstand, spaeter misst nur noch
  die Kante gegen den Vorgaenger.

## 5. Rueckblick auf den Vorbericht (2026-12-09)

| Aussage dort | Ergebnis |
|---|---|
| "die Linie liegt grob 1 bis 3 Punkte je Partie hinter Tessa; wo g2-b28 steht, ist offen" (Abschnitt 2) | WIDERLEGT fuer g2-b28: +2,69 davor. Die Lesart stand auf SPRT-Marken von 80 bis 100 Partien. Lehre: Fortschrittsmarken mit fester Laenge spielen, wenn sie als Zahl gebraucht werden. |
| Rang 1: g2-b28 gegen Tessa messen | erledigt |
| Rang 3: Lehrer in einem Netz ersetzt g2-b30; "traegt der Lehrer, entfaellt der native Pfad" | Lehrer traegt NICHT (t15 / t16). Der native Pfad fuer zwei Netze je Blatt ist damit wieder der einzige Weg zu den +1,31 von g2-b30; Entscheid offen. |
| Seed-Streuung nicht nachgewiesen, tau 0,58 (k = 10) | Nachgemessen mit k = 26: Ueberstreuung fast ganz aus einer Arena (w4), in der Bauform gegen g2-b28 tau^2 0,34, also tau 0,58 wie geschaetzt (`PREREG_arena_seed_variance.md` Kopf). Mit diesem Seed-Anteil haelt g2-b87 ueber drei Seeds bei z 2,74 statt 3,34 (ebd.). |
| Rang 2: Datenmenge als wichtigster Arm | unveraendert, weiter nur offline belegt |

## 6. Versuchsplan g3 (Vorschlag, NICHT registriert)

NACHTRAG 2026-12-10: ausgearbeitet in `PREREG_entity_g3_window.md` par.12, seit 2026-12-11 `PREREG_entity_g3_experiment_plan.md`; die Tabellen unten sind damit
ueberholt. Dort: Plan T als 2^(4-1) mit zwei Seeds je Zelle (Fenstergroesse, Form-Ziel aus der Suche, Chip-Gedaechtnis, Weight Decay), Plan S auf
g2-b87 vor der Erzeugung mit "Einpass" statt "Versatz je Runde" (der Versatz haengt am zweiten Vorwaertspass,
`PREREG_entity_leaf_value_calibration.md` par.8.2). Dort korrigiert: die Kosten von Plan T (mit Blockkette rund
86 bis 96 statt 20 Stunden). Berichtigung zur Tabelle unten:
`PREREG_entity_aux_heads.md` par.7 ist ein Lauf OHNE die Hilfskoepfe `points` und `opp_points`, kein Hilfskopf
"Spaltenvollendung" (am 2026-12-10 nachgelesen).

Budget: hoechstens 16 Laeufe, Mindestaufloesung IV. Vorschlag: zwei Plaene zu je 8 Laeufen, 2^(4-1) mit
Generator D = ABC (Haupteffekte frei, Zweifach-Wechselwirkungen paarweise vermengt: AB mit CD, AC mit BD, AD mit
BC).

**Fest, kein Faktor:** Blockform g2-b87 (Nutzer-Regel erfuellt, `PREREG_entity_round_result_heads.md:640-643`),
Eingangsskalierung (g3 par.8), eine Klasse ohne Sockel / Schwarm (g3 par.4), Stauchung des ERZEUGERS (g3 par.9),
Record-Felder (g3 par.6 / par.7).

**Plan T: Trainingshebel, vor der Erzeugung festlegen (8 Laeufe)**

| Faktor | Stufen | Stand |
|---|---|---|
| A Fenstergroesse | 26.000 / 52.000 Partien | registriert als g3-b01 / g3-b02 (g3 par.4); kostet die doppelte Erzeugung |
| ~~B Altbestand im Fenster~~ | entfaellt | NACHTRAG 2026-12-10: Frage vom Nutzer allgemein geschlossen (g3 par.11 A); der Platz ist frei |
| C Form-Ziel aus der Suche | aus / an | Records gebaut, Verlust und Cache-Feld offen (g3 par.6) |
| D vierter Platz, Nutzer-Wahl | Hilfskopf Spaltenvollendung (`PREREG_entity_aux_heads.md` par.7, offener Nutzer-Entscheid) ODER Chip-Gedaechtnis (g3 par.8) ODER Anteil sauberer Partien (g3 par.10 Schritt 3, unregistriert) | keiner gebaut bzw. freigegeben; beim Chip-Gedaechtnis ist ungeprueft, ob der g3-Erzeuger die Daten dafuer liefert (g3 par.8 nennt das als Grund des Scheiterns in g2) |

NACHTRAG 2026-12-10: ohne B bleiben A, C und D. Das sind 2^3 = 8 Laeufe vollstaendig (alle Wechselwirkungen
frei); bleibt auch D leer, 2^2 = 4 Laeufe, und die Schwelle je Haupteffekt steigt um den Faktor 1,41.
Jeder Lauf: ein Training mit eigenem Seed, Bloecke nach g2-b87, eine Arena fester Laenge gegen dieselbe Referenz
(den g3-Erzeuger).

**Plan S: Suchknoepfe auf dem fertigen Netz, jederzeit (8 Laeufe)**

| Faktor | Stufen | Stand |
|---|---|---|
| A Stauchung je Runde | aus / gefittet | Spec-Feld vorhanden, Fit-Basis entschieden (`PREREG_entity_leaf_value_calibration.md:393`) |
| B Versatz je Runde | aus / gefittet | Spec-Feld NICHT gebaut (g3 par.10) |
| C Tree Reuse (Ast U) | aus / an | gebaut, Smoke auf dem heutigen Suchpfad offen (g3 par.3) |
| D Huellenprofil | Profil v23 / je Traeger neu | Fit-Werkzeug ggf. nachzubauen (Vorbericht 5a) |

Plan S trifft Posten 2 direkt (A, B) und kann schon auf g2-b87 laufen, bevor die g3-Erzeugung fertig ist.

**Nach g4 (ueberzaehlig oder nicht baureif):** Ast W (nicht gebaut; die Paarung W x U verlangt nach g3 par.5 Nr. 4
ein volles 2x2 und passt nicht in einen Plan, der AB mit CD vermengt), SR5 / ST / S1 bis S4 (Bauprogramm, kein
Faktor; S4 aendert die Eingabebreite und definiert eine Generation), nativer Pfad fuer zwei Netze je Blatt.

**Fallzahl (HERLEITUNG; Block-SD 5,7 gerechnet, gemessen im Mittel 6,01; Seed-Streuung tau^2 0,36, gemessen 0,34
in der Bauform gegen g2-b28, `PREREG_arena_seed_variance.md`):**

| Aufbau je Lauf | Varianz je Lauf | SE Haupteffekt bei 8 Laeufen (4 gegen 4) | sichtbar ab (z 2) |
|---|---|---|---|
| Plan T, 1 Arena-Seed, 40 Bloecke | 0,81 + 0,36 | 0,76 | rund 1,5 Punkte |
| Plan T, 2 Arena-Seeds, 80 Bloecke | 0,41 + 0,36 | 0,62 | rund 1,2 Punkte |
| Plan S, selbes Netz, 80 Bloecke | 0,41 | 0,45 | rund 0,9 Punkte |

Mit 16 statt 8 Laeufen in einem Plan fiele die Schwelle um den Faktor 0,71 (Plan T mit 80 Bloecken: rund 0,9
Punkte). Die belegten Hebel der Linie liegen bei 1,3 bis 1,6 Punkten; ein Plan T mit 8 Laeufen und 40 Bloecken
saehe sie nur knapp. Empfehlung: 8 + 8 beibehalten und Plan T mit 80 Bloecken je Lauf spielen (eine
Aufteilung 12 + 4 gibt es nicht, 12 ist keine Zweierpotenz).

**Kosten (gemessene Planungsgroessen, Summe HERLEITUNG):**
- Arena Entity gegen Entity 5,7 bis 5,8 s je Partie, 2.270 bis 2.330 s je 400 Partien, 14 Threads, ohne
  Nebenlast (t17 / t18, hier aus den Artefakten gelesen); gegen Tessa 8,0 s je Partie, 3.192 bis 3.198 s.
- Training 8 Epochen 2.608 bis 4.070 s (`PREREG_entity_round_result_heads.md:583`); Cache-Neubau eines neuen
  Fensters 7.061 s einkernig auf der Zweitmaschine (`tools/chains/entity_g2_b07_report.md:36-37`).
- Self-Play 3,31 s je Partie (g1k nativ @400, 10 Threads, `docs/measured_runtimes.md:95`): 26.000 Partien rund
  24 h, 52.000 rund 48 h auf einer Maschine; die tatsaechliche Rate der g2-Erzeugung ist hier nicht nachgelesen.
- Plan T mit 80 Bloecken: 8 x (Training + Bloecke + 2 Arena-Seeds) rund 8 x 2,5 h = 20 h; Plan S: 8 x 2
  Arena-Seeds rund 10 h. Die Laufzeit der zweistufigen Blockkette von g2-b87 ist nicht nachgelesen.

**Widerspruch, vor der Registrierung zu loesen:** `PREREG_entity_g3_window.md` par.5 schliesst einen faktoriellen
Sweep noch aus und verlangt Einzelarme plus Paket-Arm; der Nutzer-Entscheid vom 2026-12-10 (16 Laeufe,
Aufloesung IV) ist neuer, steht aber nur im Vorbericht und im Skill.

## 7. Offene Messungen (benannt, nicht gefahren)

1. ERLEDIGT 2026-12-11 (Abschnitt 1, Nachtrag). g2-b87 gegen `tessa_live`, feste Laenge, je Seed 200 Paare: schliesst die Transitivitaets-Luecke aus
   Abschnitt 1 und entscheidet die Erzeugerwahl mit. Kosten rund 3.200 s je Seed.
2. ERLEDIGT 2026-12-10: Lesung g2-b07 gegen g2-b01 (nicht aufloesbar, Abschnitt 3).
3. ERLEDIGT: Versatz-Ursache entschieden (zweiter Vorwaertspass, `PREREG_entity_leaf_value_calibration.md` par.8.2); Kosten im Spiel misst g3.
4. Regel-Aenderung zum Seed-Anteil im Standardfehler: Nutzer-Entscheid (`PREREG_arena_seed_variance.md` par.4).

## 8. Offene Nutzer-Entscheide

1. **Promotion:** die Zahlenbedingung "Tessa geschlagen" ist fuer g2-b28s2 erfuellt. Promotion von g2-b28s2 nach
   `/mosaic-champion-promotion`, oder erst g2-b87 gegen Tessa messen und den staerkeren Stand nehmen?
   NACHTRAG 2026-12-11: g2-b87 gemessen, gepoolt +2,31, Siegquote 0,547 gegen Tessa (g2-b28: +2,69, 0,556); Promotion
   weiter zurueckgestellt (Nutzer 2026-12-11: *"nein machen wir noch nicht"*).
2. **Erzeuger von g3** (g3 par.11 E): g2-b28 oder g2-b87; fuer g2-b87 fehlt der Fortschritts-Lauf gegen g1-b58.
   NACHTRAG 2026-12-10: ENTSCHIEDEN, g2-b87 (g3 par.11 E); Seed und Kennung der gestauchten Identitaet offen.
3. **Rolle von g2-b87:** ersetzt es g2-b28 als Arena-Referenz, und welche Kette bauen kuenftige Bloecke
   (`PREREG_entity_round_result_heads.md:640-643`).
4. **Versuchsplan:** Faktoren und Laufzahl (Abschnitt 6), vierter Faktor in Plan T, Aufhebung von g3 par.5.
5. **Nativer Pfad fuer zwei Netze je Blatt:** nach t15 / t16 wieder offen.
6. Unveraendert aus `evaluations/STATUS.md:124-128`: Schliessen der g2-Stammdatei, Uebergabe-Notiz vom
   2026-12-07, Freigabe des Netz-Tilings, Arm fuer die Hilfskoepfe, Stauchung in der Promotions-Arena.

## 9. Veraltete Stellen (nur gelistet, nichts nachgezogen)

- `evaluations/STATUS.md:652` (1a, Fortschrittsmarke): "g1 9:31, Margin -11,7 | naechste Marke mit g2"; die
  Marke g2-b28 liegt vor.
- `evaluations/STATUS.md:677-678`: "das erste Tor ist Tessa eingeholt"; die Zahlenbedingung ist erfuellt.
- `evaluations/STATUS.md:42-45`: die Arena g2-b28 gegen Tessa gilt dort als "nicht gelesen"; sie ist hier
  nachgerechnet, aber weiter in keiner Prereg registriert.
- `evaluations/STATUS.md:680-685` (Abschnitt 3): Prereg-Bestand "Stand 2026-12-02"; ob die Zahl 5 OFFEN noch
  stimmt, nicht geprueft.
- `evaluations/STATUS.md:645`, `:648`: "S1 parallel zum g2-Training", Chip-Gedaechtnis "ab g2-Training" (aus dem
  Vorbericht uebernommen, Zeilen hier nachgelesen, Sachstand nicht neu geprueft).
- `PREREG_entity_g3_window.md` par.3 ("jeder Ast bekommt einen eigenen Arm") und par.5 gegen den Entscheid zum
  Versuchsbudget.
- `.claude/skills/mosaic-generation-gap-report/SKILL.md`: nennt fuer Subagenten Opus; CLAUDE.md verlangt seit
  2026-12-10 Sonnet. Planungsgroesse "Block-SD rund 5,7": in der Tessa-Arena 6,31.
- Die vier Kopf-Formulierungen aus Abschnitt 7 des Vorberichts ("Stufe 2 laeuft", "Seed 2 LAEUFT", "t11 bis t13
  stehen aus", "S0 im Self-Play ungeprueft") finden sich per grep in den Entity-Preregs nur noch an einer Stelle
  (`PREREG_entity_search_generations.md`, nicht gelesen).

## Pruefung

Ob dieser Bericht trug, entscheidet nur die naechste gepaarte Arena gegen Tessa
(`PREREG_entity_search_generations.md` par.7), nicht seine Plausibilitaet.
