# g2-b87 gegen Tessa und gegen g1-b58: Bericht der Zweitmaschine

Stand 2026-12-11. Auftrag `tools/chains/entity_g2_b87_tessa_remote.md` (Hauptmaschine, SHA256 beginnt mit
173ECA011D12, lokal gegen die Freigabe geprueft). Abschnitt 2: Tessa-Arena 2026-12-10 23:12 bis 2026-12-11 00:58;
Abschnitt 2b: g1-b58-Arena 00:58 bis 02:15. Reine Messung, kein Verdikt, kein Eintrag in `tools/elo_tracker.py`.

## 1. Aufbau

- Stand: HEAD be26f1c, Wheel unveraendert (pyd 28.151.296 Bytes, Zeitstempel 2026-12-08 09:15), also derselbe Stand
  wie die g2-b28-Tessa-Arena (`entity_g2_b28_tessa_report.md`).
- Kandidaten: `g2-b87s1`, `g2-b87s2` (`models/alphazero_g2-b87sN_leafeu.onnx`, Spec `models/g2-b87sN.spec.json`,
  bytegleich mit `g2-b28sN.spec.json`; Paritaetsartefakte beider Seeds bestanden).
- Tessa: `tessa_live` = `models/alphazero_v35-b16_brierbest.onnx`, Spec `models/v35-b16_brierbest.spec.json`.
- Referenz 2b: `g1-b58` (`models/alphazero_g1-b58_leafeu.onnx`, Spec `models/g1-b58.spec.json`); die fehlende
  `alphazero_g1-b58_leafeu.onnx.ref.txt` wurde von der Hauptmaschine kopiert (Hash gleich), sonst nichts veraendert.
- Gemeinsam: `tools/paired_gating.py`, 400 Sims je Seite, c_puct 1,5, Block 5, h1 0,65, `--max-pairs 200
  --fixed-length` (SPRT nur mitgeschrieben), `--board-calls sequential`, `--log-games`, `MOSAIC_ENTITY_NATIVE=1`
  (im Artefakt unter `mosaic_env`), 14 Threads, alle vier Laeufe nacheinander.
- Befehl Tessa (je Seed, `$v` = g2-b87sN, `$s` = Seed):
  `python -X utf8 -u tools/paired_gating.py --model-a models/alphazero_$v_leafeu.onnx --model-b
  models/alphazero_v35-b16_brierbest.onnx --name-a $v --name-b tessa_live --spec-a models/$v.spec.json --spec-b
  models/v35-b16_brierbest.spec.json --max-pairs 200 --fixed-length --sims 400 --c-puct 1.5 --block-size 5 --h1 0.65
  --seed $s --threads 14 --board-calls sequential --log-games --no-promote-winner --out <artefakt>`,
  danach `arena_round_breakdown.py`, `arena_column_probe.py`, `plate_points_from_arena.py --block 5`.
  Seeds 20268713 (Seed 1) und 20268723 (Seed 2), vor dem Start im lokalen Baum als frei geprueft.
- Befehl 2b: `tools/chains/entity_g2_progress_arena.ps1 -Candidates g2-b87s1,g2-b87s2` (Seite A = g1-b58,
  B = Kandidat, Seed 20263101 fuer beide, Defaults 14 Threads / sequential), mit denselben drei Auswertungen.
- Nebenlast: keine. Waehrend der Laeufe nur Dateilesen (grep, Terminalanzeige); die Auswertung lief erst nach dem
  Ende des letzten Laufs. Laufzeiten daher NICHT gebremst.
- Artefakte (`evaluations/artifacts/`): `paired_g2-b87sN_vs_tessa_live_s<seed>_fixed200.json` mit
  `arena_rounds_tessa_*`, `arena_columns_tessa_*`, `plate_points_tessa_*`; dazu
  `progress_g1-b58_vs_g2-b87sN_s20263101_fixed200.json` mit `progress_g2-b87sN_{rounds,columns,plate_points}.json`.
  Spalten-Sonde in allen vier Laeufen GRUEN, 400/400 Partien nachgespielt, 0 divergiert; Bilanz-Waechter der
  Rundenauswertung 400/400.

## 2. Ergebnis gegen Tessa

Margin = Endstand g2-b87 minus Tessa, Punkte je Partie, Mittel ueber Bloecke zu 5 Paaren (n = 40 Bloecke je Seed,
Grundmenge 400 Partien je Seed). Siegquoten-z: je Block Siege von g2-b87 / 10 minus 0,5, Mittel / SE ueber die
Bloecke. KI = Mittel +- 1,96 SE.

| Seed | Siege b87 : Tessa | Margin je Partie | SE | z | KI 95 % | Siegquote | z Siegquote | report_mcnemar_p |
|---|---|---|---|---|---|---|---|---|
| 1 | 232 : 168 | +3,77 | 0,99 | +3,82 | [+1,83; +5,70] | 0,580 | +3,06 | 0,00097 |
| 2 | 206 : 194 | +0,85 | 0,85 | +1,00 | [-0,82; +2,51] | 0,515 | +0,68 | 0,61 |
| gepoolt (80 Bloecke) | 438 : 362 | **+2,31** | **0,67** | **+3,46** | [+1,00; +3,61] | 0,548 | +2,74 | |

Paare (2:0 / 1:1 / 0:2 aus Sicht g2-b87): Seed 1 61 / 110 / 29, Seed 2 51 / 104 / 45.

Zum Vergleich g2-b28 (gleicher Code- und Wheel-Stand, andere Seeds 20262813/20262823): +2,59 / +2,79, gepoolt
+2,69 (SE 0,71, z +3,81); Siegquoten-z 1,93 / 3,02, gepoolt 3,25. Die beiden Seeds von g2-b87 liegen gegen Tessa
weit auseinander (Differenz 2,92 Punkte je Partie, bei SE 0,99 und 0,85); bei g2-b28 lagen sie 0,20 auseinander.
Ob das am Trainings-Seed oder am Arena-Seed liegt, trennt diese Messung nicht: Seed 1 und 2 sind zwei Trainings UND
zwei Arena-Seeds. Abschnitt 4 (gleicher Arena-Seed fuer beide) zeigt die umgekehrte Reihenfolge der Seeds.

Einheiten-Hinweis wie bei g2-b28: `plate_points_from_arena.py` meldet unter `marge` die doppelte Zahl (+7,53 in
Seed 1), unter `punkte` dieselbe Zahl wie hier (+3,77 / +0,85).

## 3. Gegen Tessa: Rundensaldo und Kennzahlen

Aus `arena_round_breakdown.py`, dort B minus A = Tessa minus g2-b87; hier VORZEICHEN UMGEDREHT, also g2-b87 minus
Tessa, Punkte je Brett (n = 400 Bretter je Seite, 40 Bloecke), |z| in Klammern. Endwertung = gepaarte
Plattenpunkte aus `plate_points_from_arena.py` (z dort ueber 200 Paare, nicht ueber Bloecke).

| Rundensaldo | R1 | R2 | R3 | R4 | R5 | Endwertung | Endstand |
|---|---|---|---|---|---|---|---|
| Seed 1 | +1,50 (18,0) | -0,18 (0,5) | -0,72 (1,6) | -0,27 (0,5) | **+2,70 (5,9)** | +0,74 (2,1) | +3,77 |
| Seed 2 | +1,36 (12,6) | -0,12 (0,4) | **-2,24 (5,2)** | -1,32 (2,8) | **+2,85 (5,5)** | +0,32 (0,9) | +0,85 |

- Runde 1 und Runde 5 gewinnt g2-b87 in beiden Seeds, fast gleich stark. R1 laeuft ueber die Rundenstrafe:
  Tessa nimmt den Startspielerstein oefter (0,44 / 0,38 je Brett, z 11,2 / 9,4). R5 ueber Tiling-Punkte
  (+2,10 / +1,84) und Spezialpunkte (+0,62 / +1,19).
- Die Seeds trennen sich in R3/R4: Seed 2 verliert dort 3,56 Punkte je Brett, Seed 1 0,99. In Seed 2 R3
  Spezialpunkte -0,94 (z 5,9), Tiling -0,76, Strafe +0,88 Punkte mehr als Tessa.
- Ueber alle Runden zieht g2-b87 seltener in die Reihen 4 bis 6 (-1,39 / -1,57 Zuege je Brett, z 10,5 / 11,7) und
  oefter direkt auf die Strafleiste (+0,55 / +0,51 Zuege, z 6,1 / 5,5); Steine auf der Strafleiste +1,52 / +1,95.

Standard-Kennzahlen (`arena_column_probe.py`, Mittel je Brett, n = 400 Bretter je Seite und Seed):

| Kennzahl | b87 s1 | Tessa s1 | b87 s2 | Tessa s2 |
|---|---|---|---|---|
| Punkte (eigenes Niveau) | 59,85 | 56,08 | 59,21 | 58,37 |
| Margin zum Gegner | +3,77 | -3,77 | +0,85 | -0,85 |
| Reihenfuellung (Summe) | 18,31 | 17,77 | 18,18 | 18,04 |
| volle Reihen | 0,14 | 0,06 | 0,13 | 0,07 |
| lange Reihen begonnen / vollendet | 4,16 / 3,04 | 4,54 / 3,21 | 3,98 / 3,04 | 4,65 / 3,23 |
| volle Spalten | 0,88 | 1,01 | 0,96 | 1,04 |
| max. Spaltenhoehe | 5,61 | 5,73 | 5,67 | 5,71 |
| Spalten >= 4 / >= 3 | 2,37 / 3,40 | 2,34 / 3,24 | 2,32 / 3,36 | 2,43 / 3,30 |
| Strafleiste gesamt (Strafpunkte) | 9,25 | 7,72 | 9,37 | 7,42 |

Dasselbe Bild wie g2-b28: rund 1,5 bis 2 Strafpunkte je Partie mehr als Tessa, dafuer mehr Reihenfuellung und
volle Reihen. Tessa beginnt und vollendet mehr lange Reihen und hat mehr volle Spalten.

**Wertungsplatten gegen Tessa**, gepaart g2-b87 minus Tessa, Punkte je Partie mit aktivem Kriterium, 95-%-KI ueber
die Paare (n Paare je Kriterium 64 bis 83):

| Kriterium | Seed 1 | Seed 2 |
|---|---|---|
| Mehrfarbige Felder | **+2,30 [1,43; 3,18]** | **+1,56 [0,62; 2,51]** |
| Horizontale Reihen | +0,26 [0,09; 0,43] | +0,13 [-0,15; 0,41] |
| Diagonale Reihen | +0,19 [-0,23; 0,62] | +0,15 [-0,26; 0,56] |
| Farbenreiche Reihen | +0,08 [-0,11; 0,27] | -0,05 [-0,23; 0,13] |
| Aeussere Felder | +0,05 [-0,24; 0,34] | +0,06 [-0,28; 0,39] |
| Eckplatten | -0,20 [-1,05; 0,64] | -0,14 [-0,80; 0,52] |
| Vertikale Reihen | -0,22 [-1,40; 0,95] | -0,23 [-1,19; 0,73] |
| Spezialfelder | -0,66 [-1,42; 0,11] | -0,53 [-1,28; 0,23] |
| Plattenpunkte gesamt (200 Paare) | +0,74 [0,04; 1,44] | +0,32 [-0,41; 1,04] |

## 4. Ergebnis gegen g1-b58 (Abschnitt 2b)

Seite A = g1-b58, B = g2-b87sN, Arena-Seed 20263101 fuer beide Kandidaten. Vorzeichen hier: Kandidat minus g1-b58,
Punkte je Partie, 40 Bloecke je Seed, Grundmenge 400 Partien je Seed.

| Seed | Siege b87 : g1-b58 | Margin je Partie | SE | z | KI 95 % | Siegquote | z Siegquote | report_mcnemar_p |
|---|---|---|---|---|---|---|---|---|
| 1 | 244 : 156 | +4,68 | 1,09 | +4,29 | [+2,54; +6,82] | 0,610 | +4,31 | 1,6e-05 |
| 2 | 261 : 139 | +6,10 | 0,97 | +6,27 | [+4,19; +8,00] | 0,653 | +5,91 | 5,0e-09 |
| gepoolt (80 Bloecke) | 505 : 295 | **+5,39** | **0,73** | **+7,37** | **[+3,96; +6,82]** | 0,631 | +7,21 | |

Paare (2:0 / 1:1 / 0:2 aus Sicht g2-b87): Seed 1 73 / 98 / 29, Seed 2 86 / 89 / 25.

Leseregel des Auftrags (gepoolt, untere KI-Grenze > 0 heisst Fortschritt): untere Grenze +3,96. Entschieden wird
hier nichts. Vergleichswert g2-b28 gegen g1-b58 aus dem Auftrag: +4,33 (KI +3,20 bis +5,46, 80 Bloecke); hier aus
den Artefakten der Hauptmaschine nachgerechnet, gleiche Zahl (Seed 1 +4,86, Seed 2 +3,80, gepoolt SE 0,58).

Die Reihenfolge der Seeds ist gegen g1-b58 umgekehrt zu Tessa: hier ist Seed 2 der staerkere (+6,10 gegen +4,68,
Differenz 1,42 bei SE 1,09 und 0,97). Da hier beide auf demselben Arena-Seed spielen, ist das die Trainings-Seed-
Differenz bei festem Arena-Seed; ein Unterschied von 1,42 ist mit den SE vertraeglich (Herleitung, kein Test).

Rundensaldo (aus `arena_round_breakdown.py`, dort B minus A = Kandidat minus g1-b58, KEIN Vorzeichenwechsel;
Punkte je Brett, |z| in Klammern; Endwertung gepaart aus `plate_points_from_arena.py`, z ueber 200 Paare):

| Rundensaldo | R1 | R2 | R3 | R4 | R5 | Endwertung | Endstand |
|---|---|---|---|---|---|---|---|
| Seed 1 | -0,26 (2,3) | +1,02 (3,3) | +1,02 (2,8) | +1,32 (2,2) | +0,11 (0,2) | +1,46 (4,0) | +4,68 |
| Seed 2 | -0,29 (2,0) | +1,12 (4,0) | +0,35 (0,8) | +1,78 (3,1) | +1,27 (2,5) | +1,86 (4,5) | +6,10 |

- Gegen g1-b58 kommt der Vorsprung aus R2 bis R5 und der Endwertung, getragen von Tiling-Punkten (+6,11 / +5,89 je
  Brett ueber alle Runden, z 8,0 / 8,7) und mehr gelegten Steinen (+0,78 / +0,56); R1 geht knapp an g1-b58
  (g2-b87 nimmt den Startspielerstein oefter, +0,44 / +0,38).

Standard-Kennzahlen (`arena_column_probe.py`, Mittel je Brett, n = 400 Bretter je Seite und Seed):

| Kennzahl | b87 s1 | g1-b58 | b87 s2 | g1-b58 |
|---|---|---|---|---|
| Punkte (eigenes Niveau) | 58,20 | 53,52 | 59,80 | 53,70 |
| Margin zum Gegner | +4,68 | -4,68 | +6,10 | -6,10 |
| Reihenfuellung (Summe) | 18,47 | 17,55 | 18,54 | 17,85 |
| volle Reihen | 0,18 | 0,07 | 0,17 | 0,07 |
| lange Reihen begonnen / vollendet | 4,34 / 3,08 | 4,23 / 3,16 | 4,15 / 3,15 | 4,29 / 3,19 |
| volle Spalten | 1,01 | 0,85 | 1,05 | 0,84 |
| max. Spaltenhoehe | 5,71 | 5,60 | 5,69 | 5,64 |
| Spalten >= 4 / >= 3 | 2,42 / 3,41 | 2,36 / 3,26 | 2,41 / 3,39 | 2,37 / 3,31 |
| Strafleiste gesamt (Strafpunkte) | 9,63 | 8,50 | 9,08 | 8,47 |

**Wertungsplatten gegen g1-b58**, gepaart g2-b87 minus g1-b58, 95-%-KI ueber die Paare (n Paare je Kriterium 61 bis
89; gleicher Arena-Seed, daher in beiden Seeds dieselben Paarzahlen):

| Kriterium | Seed 1 | Seed 2 |
|---|---|---|
| Vertikale Reihen | +1,20 [-0,06; 2,47] | +1,43 [0,04; 2,83] |
| Mehrfarbige Felder | +1,02 [-0,10; 2,13] | +1,16 [-0,01; 2,34] |
| Spezialfelder | +0,88 [0,16; 1,59] | +0,57 [-0,14; 1,29] |
| Eckplatten | +0,07 [-0,78; 0,91] | +0,74 [-0,04; 1,52] |
| Diagonale Reihen | -0,00 [-0,29; 0,29] | +0,54 [0,13; 0,94] |
| Aeussere Felder | +0,40 [0,13; 0,67] | +0,51 [0,20; 0,81] |
| Horizontale Reihen | +0,47 [0,16; 0,79] | +0,32 [0,02; 0,62] |
| Farbenreiche Reihen | +0,08 [-0,10; 0,26] | -0,00 [-0,23; 0,23] |
| Plattenpunkte gesamt (200 Paare) | +1,46 [0,74; 2,18] | +1,86 [1,04; 2,68] |

## 5. Laufzeit (aus dem `laufzeit`-Block der Artefakte, nicht gebremst)

| Lauf | wanduhr_s | cpu_s | threads | s je Partie |
|---|---|---|---|---|
| Tessa Seed 1 | 3192,4 | 14.702,2 | 14 | 7,98 |
| Tessa Seed 2 | 3174,7 | 14.625,6 | 14 | 7,94 |
| g1-b58 Seed 1 | 2309,2 | 10.565,5 | 14 | 5,77 |
| g1-b58 Seed 2 | 2256,9 | 10.384,4 | 14 | 5,64 |

Die Auswertungen (Runden, Spalten, Platten) brauchen je Lauf unter 1 s (eigene `laufzeit`-Bloecke). Tessa-Arena
wie bei g2-b28 (8,00 / 7,98 s je Partie).

## 6. Offen / nicht gemacht

- Kein Eintrag in `tools/elo_tracker.py`, kein Verdikt (nicht beauftragt).
- Kein dritter Seed (nur auf neue Anweisung).
- Die Seed-Streuung gegen Tessa (Abschnitt 2) ist nicht zerlegt: Trainings-Seed und Arena-Seed sind dort
  verschraenkt. Eine Trennung braeuchte z.B. beide Kandidaten auf demselben Tessa-Arena-Seed (nicht gelaufen).
- Seed-Kennungen 20268713/20268723 nur im lokalen Baum als frei geprueft, nicht auf der Hauptmaschine.
