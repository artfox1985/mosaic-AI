# Arena t17 und K8a, g2-b87sN gegen g2-b28sN: Bericht der Zweitmaschine

Auftrag: `tools/chains/entity_g2_b87_arena_remote.md` aus der Freigabe der Hauptmaschine (Fassung 21:26,
Abschnitte 1 bis 5). Registrierung: `evaluations/PREREG_entity_round_result_heads.md` par.11. Abschnitt 6
(Fast-Forward auf `01c7e0b5`, Stufe 2/3, g2-b07) ist NICHT Teil dieses Laufs; Nutzer-Entscheid: macht jemand
anderer.

## 1. Umgebung und Vorbedingungen

- Git: HEAD `0946d3cb`; `git merge-base --is-ancestor 0946d3cb HEAD` und `... HEAD 128f8a61` beide `0`.
  Lokale Aenderungen unberuehrt.
- Wheel nicht neu gebaut: `mosaic_rust.cp314-win_amd64.pyd` 09:15:14, 28.151.296 Bytes, juengstes Wheel in
  `target/wheels` 09:15:06; die Gleichheitspruefung `arena_load_bytecheck_second_machine_f93cfbe4.json` (GLEICH)
  entstand danach (09:18). Also weiter `f93cfbe`.
- Nebenlast: waehrend beider Arenen und beider K8a-Laeufe lief auf dieser Maschine nichts anderes (nur
  Datei-Lesezugriffe dieser Sitzung). Laufzeiten nicht gebremst.
- Zwischenfall Seed 2: der erste Start (21:41:39) brach sofort ab, woertlich:
  `Python was not found; run without arguments to install from the Microsoft Store, or disable this shortcut
  from Settings > Apps > Advanced app settings > App execution aliases.` /
  `Arena g2-b28s2 gegen g2-b87s2 fehlgeschlagen (9009); Kette haelt an (nicht reparieren, melden)`.
  Ursache laut `AppXDeploymentServer/Operational`: Windows hat um 21:41:38-39 das Paket
  `PythonSoftwareFoundation.PythonManager_26.5.240.0` neu registriert; danach loeste `python` auf den
  Store-Platzhalter auf. Der Nutzer hat die App-Ausfuehrungsaliase selbst korrigiert; der Interpreter
  (`pythoncore-3.14-64`, 3.14.6) und das Wheel waren unberuehrt. Kein s2-Artefakt aus dem Fehlstart. Neustart
  Seed 2 um 21:50:34 nach erneutem DryRun, unveraenderte Kettenvorgaben.

## 2. Dateien aus der Freigabe (Abschnitt 3)

Alle zwoelf Dateien waren lokal noch nicht vorhanden, kopiert und per SHA256 gegen M: geprueft.

| Datei | s1 gleich | s2 gleich |
| --- | --- | --- |
| `models/alphazero_g2-b87sN.pth` | ja | ja |
| `models/alphazero_g2-b87sN_leafeu.onnx` | ja | ja |
| `models/alphazero_g2-b87sN_leafeu.onnx.ref.txt` | ja | ja |
| `models/g2-b87sN.spec.json` | ja | ja |
| `evaluations/artifacts/entity_native_margin_parity_g2-b87sN.json` (`bestanden` true) | ja | ja |
| `evaluations/artifacts/round_block_posttrain_g2-b87sN.json` | ja | ja |

- Spec `g2-b87sN.spec.json` bytegleich zu `g2-b28sN.spec.json`: s1 ja, s2 ja (SHA256). Die Spec traegt kein
  `leaf_value_round_scale`, also keine Stauchung (wie g2-b28).
- Keine `.sources.json` zu g2-b87 vorhanden oder angelegt. DryRun beider Seeds: beide Seiten "ist ein
  gemeinsames Netz (keine Tuerme-Quellen)".

## 3. Arena t17 (A = g2-b28sN, B = g2-b87sN)

Je Seed 200 Paare = 400 Partien, 40 Bloecke a 5 Paare, @400, c_puct 1,5, nativ, 14 Threads, sequential, Basis-Seed
20263101.

Ausgabe `python -X utf8 tools/probes/towers_arena_block_summary.py t17 g2-b87`, woertlich:

```
Seed 1: n = 200 Paare = 40 Bloecke, Margin je Partie B-A 0.13 SE 0.83 z 0.16 | wanduhr_s 2287.0 s_je_partie 5.72
    net Runde 1: 0.30 z 2.14
    net Runde 2: 0.52 z 1.69
    net Runde 3: 0.53 z 1.62
    net Runde 4: -0.21 z -0.40
    net Runde 5: -0.70 z -1.23
    net Runde all: 0.43 z 0.65
    tiling_horizontal Runde all: 0.39 z 1.11
    tiling_vertical Runde all: -0.59 z -1.53
    special_points Runde all: -0.62 z -3.39
    floor_tiles Runde all: -0.39 z -1.20
    g2-b28s1: volle_spalten 1.03 spalten_max_hoehe=5.73 spalten_ge4=2.38 spalten_ge3=3.28 zeilen_voll=0.14 zeilen_fuellung_summe=18.23 spezialfelder_belegt=1.53 punkte=57.63 strafleiste_gesamt=9.37
    g2-b87s1: volle_spalten 0.90 spalten_max_hoehe=5.63 spalten_ge4=2.29 spalten_ge3=3.31 zeilen_voll=0.17 zeilen_fuellung_summe=18.16 spezialfelder_belegt=1.33 punkte=57.77 strafleiste_gesamt=8.98
    Plattenpunkte A-B 0.30 [-0.36; 0.96]
Seed 2: n = 200 Paare = 40 Bloecke, Margin je Partie B-A 2.55 SE 0.71 z 3.58 | wanduhr_s 2330.0 s_je_partie 5.83
    net Runde 1: 0.16 z 1.14
    net Runde 2: 2.27 z 8.42
    net Runde 3: 0.05 z 0.11
    net Runde 4: 0.18 z 0.34
    net Runde 5: -0.51 z -0.98
    net Runde all: 2.17 z 3.04
    tiling_horizontal Runde all: 1.49 z 4.23
    tiling_vertical Runde all: 0.76 z 1.82
    special_points Runde all: 0.09 z 0.43
    floor_tiles Runde all: 0.04 z 0.09
    g2-b28s2: volle_spalten 1.05 spalten_max_hoehe=5.70 spalten_ge4=2.29 spalten_ge3=3.35 zeilen_voll=0.09 zeilen_fuellung_summe=18.02 spezialfelder_belegt=1.41 punkte=55.87 strafleiste_gesamt=9.05
    g2-b87s2: volle_spalten 0.97 spalten_max_hoehe=5.68 spalten_ge4=2.35 spalten_ge3=3.37 zeilen_voll=0.14 zeilen_fuellung_summe=18.23 spezialfelder_belegt=1.40 punkte=58.42 strafleiste_gesamt=9.10
    Plattenpunkte A-B -0.39 [-1.06; 0.29]
gepoolt: 80 Bloecke, Margin je Partie B-A 1.34 SE 0.56 z 2.39 -> TRAEGT
```

Einheiten (im Code geprueft):

- **Margin B-A:** Endstand-Punkte je Partie. `towers_arena_block_summary.py:63` teilt `b_score - a_score` je Paar
  durch 2; `a_score`/`b_score` in `per_pair_scores` sind die Summe der zwei Partien des Paares (Paar 0 s1:
  144 / 138). Grundmenge: je Seed 200 Paare = 400 Partien, Block = 5 Paare, SE ueber 40 (gepoolt 80) Bloecke.
  Gegenprobe s1: `avg_score_b - avg_score_a` = 57,765 - 57,635 = +0,13.
- **net Runde k:** Rundensaldo je Brett und Runde in Punkten, gepaart B minus A in der Partie, Bloecke =
  `block_seed` (Kopf von `towers_a1_t17_sN_rounds.json`, 400 Bretter je Seite).
- Achtung, eigene Fehlangabe im Zwischenstand zu Seed 1 (an die Hauptsitzung): dort stand "gepaarte Marge -0,260".
  Das ist das Feld `marge` aus `plate_points_from_arena.py`, eine Differenz ZWEIER Margen (Zeile 178 und 270-299:
  (a-b) - (b-a) = 2(a-b)), also das Doppelte der Punktedifferenz je Partie. Massgeblich ist die Zahl oben.

| Seed | Siege A / B (n = 400) | Punkte A / B | Strafleiste A / B | Margin B-A | z | wanduhr_s | s je Partie |
| --- | --- | --- | --- | --- | --- | --- | --- |
| s1 | 185 / 215 | 57,64 / 57,77 | 9,37 / 8,98 | +0,13 (SE 0,83) | 0,16 | 2287 | 5,72 |
| s2 | 181 / 219 | 55,87 / 58,42 | 9,06 / 9,10 | +2,55 (SE 0,71) | 3,58 | 2330 | 5,83 |
| gepoolt | 366 / 434 | | | **+1,34 (SE 0,56)** | **2,39** | | |

Quelle Siege/Punkte/Strafleiste: `a_wins_total`, `b_wins_total`, `avg_score_*`, `avg_floor_*` im Arena-Artefakt;
Laufzeit aus dessen `laufzeit` (14 Threads, `cpu_s` 10434,7 bzw. 10590,9). Nicht gebremst.

Verdikt nach registrierter Lesung (gepoolt, 80 Bloecke, z >= 2): **TRAEGT**. Die beiden Seeds liegen weit
auseinander (z 0,16 gegen 3,58); die Lesung ist gepoolt festgelegt, die Spreizung steht hier nur als Befund.

### Pflicht-Lesepunkte (par.11)

Netto-Margin je Runde B-A, Punkte je Brett und Runde:

| Runde | s1 | s2 |
| --- | --- | --- |
| R1 | +0,30 (z 2,14) | +0,16 (z 1,14) |
| R2 | +0,52 (z 1,69) | +2,27 (z 8,42) |
| R3 | +0,53 (z 1,62) | +0,05 (z 0,11) |
| R4 | -0,21 (z -0,40) | +0,18 (z 0,34) |
| R5 | -0,70 (z -1,23) | -0,51 (z -0,98) |

- R1 in beiden Seeds positiv (s1 mit z >= 2). Naht R4/R5: R5 in beiden Seeds negativ, keiner mit |z| >= 2.
- s2 traegt fast alles ueber R2 (+2,27, z 8,42) und tiling_horizontal (+1,49, z 4,23).
- s1: special_points -0,62 (z -3,39) gegen B; s2 dort +0,09 (z 0,43).

## 4. Standard-Kennzahlen (CLAUDE.md), je Seite A / B

Quelle: `towers_a1_t17_sN_columns.json` (Mittel je Partie und Brett, n = 400 Bretter je Seite),
`towers_a1_t17_sN_plate_points.json`, Arena-Artefakt.

1. **Reihenauslastung:** volle Zeilen s1 0,14 / 0,17, s2 0,09 / 0,14; Zeilenfuellung (Summe) s1 18,23 / 18,16,
   s2 18,02 / 18,23.
2. **Spaltenauslastung:** volle Spalten s1 1,03 / 0,90, s2 1,05 / 0,97; maximale Spaltenhoehe s1 5,73 / 5,63,
   s2 5,70 / 5,68; Spalten >= 4 s1 2,38 / 2,29, s2 2,29 / 2,35; Spalten >= 3 s1 3,28 / 3,31, s2 3,35 / 3,37.
3. **Strafleistenauslastung:** Strafleiste gesamt s1 9,37 / 8,98, s2 9,05 / 9,10 (Punkte je Brett);
   floor_tiles B-A s1 -0,39 (z -1,20), s2 +0,04 (z 0,09).
4. **Plattenpunkte je Kriterium** (Mittel ueber Bretter mit aktivem Kriterium, A / B; gepaart A-B mit 95-%-KI):

   | Kriterium | s1 A / B | s1 A-B [KI] | s2 A / B | s2 A-B [KI] |
   | --- | --- | --- | --- | --- |
   | Diagonale Reihen | 0,54 / 0,60 | -0,06 [-0,60; +0,48] | 0,77 / 0,77 | +0,00 [-0,60; +0,60] |
   | Eckplatten | 9,51 / 8,94 | +0,57 [-0,15; +1,28] | 8,79 / 9,06 | -0,27 [-0,99; +0,46] |
   | Farbenreiche Reihen | 0,15 / 0,26 | -0,10 [-0,30; +0,10] | 0,13 / 0,38 | -0,26 [-0,49; -0,03] |
   | Horizontale Reihen | 0,51 / 0,51 | +0,00 [-0,32; +0,32] | 0,34 / 0,36 | -0,02 [-0,28; +0,24] |
   | Mehrfarbige Felder | 4,97 / 5,57 | -0,61 [-1,74; +0,53] | 5,11 / 5,07 | +0,05 [-1,05; +1,15] |
   | Spezialfelder | -9,37 / -8,95 | -0,42 [-1,12; +0,28] | -9,37 / -9,15 | -0,22 [-0,90; +0,46] |
   | Vertikale Reihen | 8,09 / 6,54 | +1,55 [+0,44; +2,66] | 7,63 / 7,75 | -0,12 [-1,34; +1,11] |
   | Aeussere Felder | 10,31 / 10,14 | +0,17 [-0,11; +0,45] | 10,10 / 10,26 | -0,16 [-0,43; +0,11] |
   | Summe Platten A-B | | +0,30 [-0,36; +0,96] | | -0,39 [-1,06; +0,29] |

   Waechter: Kriteriensumme = Endwertung und Log-Endstand = scores je 400/400 bei beiden Seiten und Seeds.
5. **Eigene Punkte:** s1 57,64 / 57,77, s2 55,87 / 58,42 (Endstand je Partie).
6. **Margin zum Gegner:** B-A s1 +0,13, s2 +2,55, gepoolt +1,34 (SE 0,56) Punkte je Partie, siehe Abschnitt 3.

## 5. Zugvergleich K8a (Abschnitt 4b), nach den Arenen

Grundmenge: Drafting-Stellungen des Tessa-Val-Satzes, 100 je Runde, 500 je Seed (aus 438 Partien). Einheit:
Anteil Stellungen mit anderem gewaehltem Zug (volle Aktion inkl. moon_order) @400; SE mit Partie als Block.
A/B = g2-b28sN gegen g2-b87sN, gleicher Such-Seed; A/A = g2-b28sN mit Such-Seed 1 gegen Such-Seed 2. |dRV| =
mittlere Betragsdifferenz des Wurzelwerts (`tree.win_pct/100`, Einheit Wahrscheinlichkeit). `--threads 14`.

| Runde | s1 A/B | s1 A/A | s1 \|dRV\| A/B | s2 A/B | s2 A/A | s2 \|dRV\| A/B |
| --- | --- | --- | --- | --- | --- | --- |
| R1 | 0,28 (0,045) | 0,27 (0,045) | 0,0222 | 0,39 (0,049) | 0,16 (0,037) | 0,0235 |
| R2 | 0,36 (0,048) | 0,29 (0,046) | 0,0204 | 0,33 (0,047) | 0,24 (0,043) | 0,0228 |
| R3 | 0,22 (0,042) | 0,22 (0,042) | 0,0197 | 0,23 (0,042) | 0,21 (0,041) | 0,0295 |
| R4 | 0,28 (0,045) | 0,12 (0,033) | 0,0328 | 0,23 (0,042) | 0,15 (0,036) | 0,0337 |
| R5 | 0,00 (0,000) | 0,10 (0,030) | 0,0000 | 0,00 (0,000) | 0,08 (0,027) | 0,0000 |
| gesamt | **0,228 (0,019)** | 0,200 (0,018) | 0,0190 (SE 0,0008) | **0,236 (0,019)** | 0,168 (0,017) | 0,0219 (SE 0,0009) |

- |dRV| A/A2 gesamt: s1 0,0064, s2 0,0068 (dort aendert der Seed auch die Rekonstruktion, Definition im Artefakt).
- R5: A/B 0 und |dRV| 0 in beiden Seeds, A/A dagegen 0,10 / 0,08. Herleitung, nicht geprueft: die Rundenbloecke
  wirken nur bis R4, in R5 rechnen beide Netze identisch und bei gleichem Seed faellt derselbe Zug.
- A/B liegt gesamt nur wenig ueber dem Rauschboden A/A (s1 +0,028, s2 +0,068). Zum Vergleich t7 (g2-b68, Bericht
  `entity_g2_b68_report.md`): A/B gesamt 0,532 / 0,476 bei A/A 0,200 / 0,168.
- Laufzeit: s1 577,8 s (cpu_s 5709,6), s2 580,7 s (cpu_s 5559,0), 14 Threads, 1,16 s je Stellung. Das Feld
  `laufzeit.gebremst` steht auf true; das ist der bekannte Fehler der Sonde (Zeile 570, `bool(args.nebenlast)`),
  massgeblich ist `nebenlast` = "keine, zweite Maschine". Nicht gebremst.

## 6. Artefakte (lokal unter `evaluations/artifacts/`)

| Datei | SHA256 (Anfang) |
| --- | --- |
| `towers_a1_t17_s1_g2-b28s1_vs_g2-b87s1_s20263101_fixed200.json` | C54D7D4CA7ABC1C6 |
| `towers_a1_t17_s1_rounds.json` | 7E710FA1CB99761A |
| `towers_a1_t17_s1_columns.json` | 04E953F33A95E363 |
| `towers_a1_t17_s1_plate_points.json` | 39A838239582195E |
| `towers_a1_t17_s2_g2-b28s2_vs_g2-b87s2_s20263101_fixed200.json` | 4CEFD95E27BBC322 |
| `towers_a1_t17_s2_rounds.json` | F7420499818AA2D9 |
| `towers_a1_t17_s2_columns.json` | 05422E10D8FD7BA5 |
| `towers_a1_t17_s2_plate_points.json` | AE4D349188C00C7B |
| `value_move_divergence_t17_s1.json` | 75DBE5F9A3C35FD1 |
| `value_move_divergence_t17_s2.json` | 24A32712FE8803E5 |

Danach STOPP auf dieser Sitzung.
