# Block-Arme am gemeinsamen Netz g2-b25sN ep2: Bericht der Zweitmaschine

Auftrag: `tools/chains/entity_g2_block_arms_remote.md`. Reihenfolge g2-b72, g2-b73, g2-b74;
der Bericht waechst je Arm.

## Umgebung

- Wheel auf f93cfbe (gebaut fuer g2-b71), nicht auf b7189a85 wie im Auftrag genannt. Die
  Gleichheitspruefung fuer genau dieses Wheel ist GLEICH
  (`evaluations/artifacts/arena_load_bytecheck_second_machine_f93cfbe4.json`, 125,3 s, 6,27 s je
  Partie), Anker-Drift gegen hv4_anchor GRUEN mit 1.763 Schritten
  (`anchor_drift_second_machine_f93cfbe4.json`).
- Nebenlast: waehrend beider Arenen lief auf dieser Maschine nichts anderes (keine Builds, keine
  Sonden). Laufzeiten sind also nicht gebremst.

## g2-b72 (soft)

### Bau (`entity_g2_single_net_block_arm.ps1`)

| Seed | best_epoch R1/R2/R3/R4 | Paritaet | Spec | A1 | Kette |
| --- | --- | --- | --- | --- | --- |
| s1 | 4/4/3/4 | bestanden | byte-gleich | 573,4 s | 607,5 s |
| s2 | 4/4/4/4 | bestanden | byte-gleich | 572,0 s | 605 s |

- Checkpoint-Pruefung (s1): `checkpoint`, `train_manifest`, `epochs` (4) und `val_cache` sind gleich
  wie bei g2-b28s1; verschieden sind nur block_form und die Ergebnisfelder. Bei s2 weichen ebenfalls
  nur Ableitungs- und Ergebnisfelder ab.
- fruehstopp_je_block s1 (Differenz zu Epoche 4): R1 -0,00235, R2 +0,00000, R3 -0,00073, R4 -0,00000.
- Artefakte: `round_block_posttrain_g2-b72s{1,2}.json`, `entity_native_margin_parity_g2-b72s{1,2}.json`,
  `models/alphazero_g2-b72s{1,2}.pth` und `_leafeu.onnx`, `models/g2-b72s{1,2}.spec.json`.

### Arena t9: A = g2-b28sN, B = g2-b72sN

Paare: 200 je Seed. Sims: @400. Bloecke: 40 je Seed, je 5 Paare. Inferenz: native, 14 Threads.
Margin = B minus A, Punkte je Partie.

| Seed | Siege A / B (n = 400) | Punkte A / B | Strafleiste A / B | Margin B-A | z | wanduhr_s | s je Partie |
| --- | --- | --- | --- | --- | --- | --- | --- |
| s1 | 223 / 177 | 59,12 / 55,80 | 8,80 / 8,63 | -3,31 (SE 0,99) | -3,34 | 2256,9 | 5,64 |
| s2 | 200 / 200 | 56,27 / 56,21 | 9,08 / 9,27 | -0,06 (SE 0,93) | -0,07 | 2285,5 | 5,71 |
| gepoolt | | | | **-1,69 (SE 0,70)** | **-2,41** | | |

Verdikt von `towers_arena_block_summary.py t9 g2-b72`: **VERLIERT** (80 Bloecke).

Netto-Margin je Runde, B-A:

| Runde | s1 | s2 |
| --- | --- | --- |
| R1 | -0,53 (z -4,10) | -0,55 (z -4,98) |
| R2 | -0,92 (z -3,33) | -0,36 (z -1,20) |
| R3 | -1,06 (z -2,61) | -0,64 (z -1,44) |
| R4 | -0,55 (z -1,03) | +0,37 (z 0,71) |
| R5 | -0,35 (z -0,67) | +0,98 (z 1,79) |

- R1 ist auf beiden Seeds deutlich negativ (z -4,1 und -5,0). Der Rest des Verlusts sitzt nur auf s1:
  dort kommen horizontale Kacheln mit -1,77 (z -4,24) und vertikale mit -0,94 (z -2,47) dazu.
- Plattenpunkte A-B: s1 -0,10 [-0,82; 0,62], s2 -0,13 [-0,91; 0,65]. Beide Intervalle schliessen 0
  ein.
- Spalten und Zeilen je Partie (A / B):

  | Groesse | s1 | s2 |
  | --- | --- | --- |
  | volle Spalten | 1,00 / 0,92 | 0,99 / 1,00 |
  | Spalten >= 4 | 2,46 / 2,32 | 2,33 / 2,33 |
  | volle Zeilen | 0,13 / 0,07 | 0,09 / 0,11 |
  | Zeilenfuellung | 18,36 / 17,96 | 18,06 / 18,14 |

- Die Plattenpunkte je Kriterium stehen in `evaluations/artifacts/towers_a1_t9_s{1,2}_plate_points.json`.
  Die Waechter sind gruen: Kriteriensumme = Endwertung und Log-Endstand = scores, je 400 von 400.
- Artefakte: `evaluations/artifacts/towers_a1_t9_s{1,2}_g2-b28sN_vs_g2-b72sN_s20263101_fixed200.json`
  plus `_rounds`, `_columns`, `_plate_points`.

## g2-b73 (Lehrer g2-b28sN, mu 0,5)

### Bau

| Seed | best_epoch R1/R2/R3/R4 | fruehstopp Block minus Haupt, Brier R1/R2/R3/R4 | Paritaet | Spec | A1 | Kette |
| --- | --- | --- | --- | --- | --- | --- |
| s1 | 4/4/3/4 | -0,00229 / -0,00046 / -0,00094 / -0,00027 | bestanden | byte-gleich | 567,7 s | 603,1 s |
| s2 | 4/4/3/4 | -0,00160 / -0,00120 / -0,00133 / -0,00020 | bestanden | byte-gleich | 562,1 s | 595,3 s |

(Zum Vergleich g2-b72s2: -0,00179 / -0,00095 / -0,00144 / -0,00007.)

- **Lehrer-Pfad, auf der Hauptmaschine ungeprueft, hier gelaufen:** je Seed wurde eine Lehrer-Tabelle
  gerechnet und gespeichert (`data/.teacher_form_172ceb17bb558a7e.pt` fuer s1,
  `data/.teacher_form_1b8fee41c3829713.pt` fuer s2), Lehrer-Ausgang `round_blocks`
  (`margin_leaf_logits`, Block der Runde der Tabellenzeile R1-R4, R5 Hauptkopf), mu 0,5,
  Quelle `next_round`. s1: 96.501 Tabellenzeilen, Anteil der Trainingszeilen mit Quelle 0,829, Anteil der
  Blockzeilen mit Quelle 1,0, davon mit Spielerwechsel 0,503, Tabellenbau 2,4 s. Kein Abbruch.
- Checkpoint-Pruefung gegen g2-b28sN: verschieden sind nur `created`, `history_selection_half`,
  `best_epoch_per_block`, `result_check_half`, `laufzeit` und das bei g2-b28 fehlende `block_form`.
  `frozen_parameters_unchanged` true.
- Hinweis aus dem Lauf: die Warnung "Cache-Umgebung weicht ab, MOSAIC_VAL_POOL: Cache=nicht gesetzt" beim
  Laden des HDF5-Caches; Schluessel ff513b06368d bestaetigt. Ob die Warnung bei g2-b72 ebenso kam, ist
  hier nicht geprueft.

### Arena t10: A = g2-b28sN, B = g2-b73sN

Bauform wie t9. Keine Nebenlast waehrend der Arena: es liefen nur Datei-Lesezugriffe.

| Seed | Siege A / B (n = 400) | Punkte A / B | Strafleiste A / B | Margin B-A | z | wanduhr_s | s je Partie |
| --- | --- | --- | --- | --- | --- | --- | --- |
| s1 | 205 / 195 | 57,15 / 56,82 | 8,86 / 8,78 | -0,33 (SE 0,98) | -0,34 | 2253,8 | 5,63 |
| s2 | 191 / 209 | 56,35 / 57,49 | 9,13 / 8,63 | +1,14 (SE 1,05) | +1,08 | 2336,7 | 5,84 |
| gepoolt | | | | **+0,40 (SE 0,72)** | **+0,56** | | |

Verdikt von `towers_arena_block_summary.py t10 g2-b73`: **OFFEN** (80 Bloecke).

Netto-Margin je Runde, B-A:

| Runde | s1 | s2 |
| --- | --- | --- |
| R1 | -0,19 (z -1,54) | -0,20 (z -1,44) |
| R2 | +0,08 (z 0,25) | +0,93 (z 3,34) |
| R3 | -1,43 (z -3,52) | -0,36 (z -0,77) |
| R4 | -0,30 (z -0,70) | +0,92 (z 1,86) |
| R5 | +0,85 (z 1,43) | -0,22 (z -0,46) |

- R1 ist auf beiden Seeds leicht negativ, aber deutlich schwaecher als bei g2-b72 (dort z -4,1 / -5,0).
- Die Seeds laufen in R2 bis R5 gegeneinander: s1 verliert R3 deutlich, s2 gewinnt R2 deutlich.
- Plattenpunkte A-B: s1 -0,66 [-1,38; 0,06], s2 -0,07 [-0,79; 0,66].
- Spalten und Zeilen je Partie (A / B):

  | Groesse | s1 | s2 |
  | --- | --- | --- |
  | volle Spalten | 1,00 / 0,97 | 1,05 / 1,03 |
  | Spalten >= 4 | 2,34 / 2,31 | 2,35 / 2,34 |
  | volle Zeilen | 0,09 / 0,12 | 0,10 / 0,09 |
  | Zeilenfuellung | 18,17 / 17,96 | 18,11 / 18,09 |

- Artefakte: `evaluations/artifacts/towers_a1_t10_s{1,2}_g2-b28sN_vs_g2-b73sN_s20263101_fixed200.json`
  plus `_rounds`, `_columns`, `_plate_points`.

## g2-b74 (Lehrer g2-b28sN, mu 0,8)

### Bau

| Seed | best_epoch R1/R2/R3/R4 | fruehstopp Block minus Haupt, Brier R1/R2/R3/R4 | Paritaet | Spec | A1 | Kette |
| --- | --- | --- | --- | --- | --- | --- |
| s1 | 4/2/1/4 | -0,00214 / -0,00014 / -0,00067 / -0,00011 | bestanden | byte-gleich | 603,2 s | nicht abgelesen |
| s2 | 4/1/4/1 | -0,00138 / -0,00208 / -0,00086 / +0,00019 | bestanden | byte-gleich | 612,0 s | 645,2 s |

- Lehrer-Tabellen: dieselben Dateien wie bei g2-b73, Status `geladen` statt gerechnet (s1
  `.teacher_form_172ceb17bb558a7e.pt`, s2 `.teacher_form_1b8fee41c3829713.pt`, je 96.501 Zeilen); der
  Tabellenschluessel haengt also nicht von mu ab. Lehrer-Ausgang `round_blocks`, mu 0,8.
- Anders als g2-b72 / g2-b73 waehlt der Fruehstopp hier fruehe Epochen (s1 R2 = 2, R3 = 1; s2 R2 = 1, R4 = 1).
- Checkpoint-Pruefung gegen g2-b28sN: Abweichungen nur in `created`, `history_selection_half`,
  `best_epoch_per_block`, `result_check_half`, `laufzeit` (plus `block_form`); `frozen_parameters_unchanged` true.

### Arena t11: A = g2-b28sN, B = g2-b74sN

Bauform wie t9. Keine Nebenlast waehrend der Arena (nur Datei-Lesezugriffe).

| Seed | Siege A / B (n = 400) | Punkte A / B | Strafleiste A / B | Margin B-A | z | wanduhr_s | s je Partie |
| --- | --- | --- | --- | --- | --- | --- | --- |
| s1 | 197 / 203 | 57,78 / 57,13 | 9,05 / 8,95 | -0,65 (SE 0,75) | -0,86 | 2239,2 | 5,60 |
| s2 | 204 / 196 | 56,81 / 56,44 | 8,53 / 9,26 | -0,37 (SE 0,93) | -0,39 | 2276,1 | 5,69 |
| gepoolt | | | | **-0,51 (SE 0,60)** | **-0,85** | | |

Verdikt `towers_arena_block_summary.py t11 g2-b74`: **OFFEN** (80 Bloecke).

Netto-Margin je Runde B-A:

| Runde | s1 | s2 |
| --- | --- | --- |
| R1 | -0,05 (z -0,42) | -0,35 (z -3,12) |
| R2 | -0,21 (z -0,72) | +0,73 (z 2,68) |
| R3 | +0,03 (z 0,08) | -1,10 (z -2,49) |
| R4 | +0,56 (z 1,04) | +0,05 (z 0,08) |
| R5 | -1,01 (z -1,82) | +0,17 (z 0,37) |

- s1: Spezialpunkte -0,49 (z -2,72); sonst kein Posten mit |z| >= 2 in der Gesamtsumme.
- Plattenpunkte A-B: s1 -0,03 [-0,68; 0,62], s2 -0,13 [-0,78; 0,52].
- Spalten/Zeilen je Partie (A / B): volle Spalten s1 1,02 / 0,97, s2 1,06 / 1,00; Spalten >= 4 s1 2,32 / 2,29,
  s2 2,34 / 2,32; volle Zeilen s1 0,11 / 0,11, s2 0,08 / 0,13; Zeilenfuellung s1 18,17 / 17,95, s2 18,05 / 18,07.
- Artefakte: `evaluations/artifacts/towers_a1_t11_s{1,2}_g2-b28sN_vs_g2-b74sN_s20263101_fixed200.json`
  plus `_rounds`, `_columns`, `_plate_points`.

## Gesamt

| Arm | Ziel der Bloecke | gepoolte Margin B-A (SE) | z | Verdikt |
| --- | --- | --- | --- | --- |
| g2-b72 | weiches Form-Ziel | -1,69 (0,70) | -2,41 | VERLIERT |
| g2-b73 | Lehrer g2-b28, mu 0,5 | +0,40 (0,72) | +0,56 | OFFEN |
| g2-b74 | Lehrer g2-b28, mu 0,8 | -0,51 (0,60) | -0,85 | OFFEN |

# Teil 2: parametrischer Kopf je Block (Anleitung Abschnitt 7.0)

## Vorbereitung

- Klon gezielt auf `0946d3c` vorgespult (Fast-Forward von `2abffc2`, Nutzer-Entscheid); beide Bereichspruefungen
  `merge-base --is-ancestor` drucken `0`. Lokale Aenderungen erhalten. Wheel NICHT neu gebaut (f93cfbe).
- Fuenf Dateien von g2-b75s1 aus der Freigabe geholt, `Get-FileHash` je Datei gleich mit der Quelle:
  `alphazero_g2-b75s1.pth`, `_leafeu.onnx`, `_leafeu.onnx.ref.txt`, `round_block_posttrain_g2-b75s1.json`,
  `entity_native_margin_parity_g2-b75s1.json`.

## g2-b75 (parametrischer Kopf `logistic`)

### Bau g2-b75s2 (g2-b75s1 von der Hauptmaschine, nicht neu gebaut)

| Seed | best_epoch R1/R2/R3/R4 | fruehstopp Block minus Haupt, Brier R1/R2/R3/R4 | Paritaet | Spec | A1 | Kette |
| --- | --- | --- | --- | --- | --- | --- |
| s2 | 4/4/4/3 | -0,00172 / -0,00055 / +0,00007 / +0,00173 | bestanden | byte-gleich | 1549,3 s | 1612 s |

- Pruefpunkte 7.2: Export meldet `metadata_props mosaic.round_block_param=logistic geschrieben` ja; native
  Paritaet meldet `rundenbloecke=true bloecke=logistic` ja; `Paritaet BESTANDEN` ja.
- Checkpoint-Pruefung gegen g2-b28s2: zusaetzlich zu den Ergebnisfeldern weichen `load_report` und `checks` ab,
  beide erklaert durch das Derivat und gleich wie bei g2-b75s1: `params_trainable` 131.848 statt 160.188,
  `block_recompute_max_abs_dev_train_fp16` 0,0 statt 1,59e-05. `frozen_parameters_unchanged` true.
- A1 dauert hier rund 2,7-mal so lange wie bei den freien Bloecken (1549 s gegen ~570 s, je 16 Threads,
  exklusiv); g2-b75s1 auf der Hauptmaschine 3292,1 s mit 6 Threads und GEBREMST.

## g2-b76 (parametrischer Kopf `logistic2`)

### Bau

| Seed | best_epoch R1/R2/R3/R4 | fruehstopp Block minus Haupt, Brier R1/R2/R3/R4 | Paritaet | Spec | A1 | Kette |
| --- | --- | --- | --- | --- | --- | --- |
| s1 | 4/4/3/4 | -0,00249 / -0,00013 / +0,00064 / +0,00107 | bestanden | byte-gleich | 1638,1 s | 1704,8 s |
| s2 | 4/2/4/4 | -0,00189 / -0,00109 / +0,00002 / +0,00059 | bestanden | byte-gleich | 1658,5 s | 1719,8 s |

- Erster echter Lauf mit `logistic2` am gemeinsamen Netz (laut Anleitung bisher ungeprueft): kein Abbruch.
- Pruefpunkte 7.2 s1: Export `metadata_props mosaic.round_block_param=logistic2 geschrieben` ja; Paritaet
  `rundenbloecke=true bloecke=logistic2` ja; `Paritaet BESTANDEN` ja.
- Checkpoint-Pruefung gegen g2-b28s1: Abweichungen wie bei g2-b75 (`load_report`: `params_trainable` 132.108;
  `checks`: Nachrechnung 0,0), sonst nur Ergebnisfelder. `frozen_parameters_unchanged` true.

- s2: Paritaet `bloecke=logistic2` ja, `BESTANDEN` ja; Abweichungen gegen g2-b28s2 wie bei s1.
- Kennung in den ONNX-Metadaten (`mosaic.round_block_param`, per `onnx.load` gelesen): g2-b75s1 / s2 `logistic`,
  g2-b76s1 / s2 `logistic2`.

### Arena t12: A = g2-b28sN, B = g2-b75sN

Bauform wie t9. Waehrend der Arena lief von dieser Sitzung nichts ausser Datei-Lesezugriffen.

| Seed | Siege A / B (n = 400) | Punkte A / B | Strafleiste A / B | Margin B-A | z | wanduhr_s | s je Partie |
| --- | --- | --- | --- | --- | --- | --- | --- |
| s1 | 197 / 203 | 57,82 / 57,43 | 9,07 / 8,39 | -0,39 (SE 0,78) | -0,50 | 6258,6 | 15,65 |
| s2 | 209 / 191 | 57,29 / 55,59 | 9,53 / 8,76 | -1,70 (SE 0,87) | -1,97 | 4995,3 | 12,49 |
| gepoolt | | | | **-1,05 (SE 0,58)** | **-1,79** | | |

Verdikt `towers_arena_block_summary.py t12 g2-b75`: **OFFEN** (80 Bloecke).

Netto-Margin je Runde B-A:

| Runde | s1 | s2 |
| --- | --- | --- |
| R1 | -0,12 (z -0,93) | -0,18 (z -1,63) |
| R2 | -0,17 (z -0,51) | -0,31 (z -1,22) |
| R3 | -0,10 (z -0,26) | -0,15 (z -0,50) |
| R4 | -0,09 (z -0,19) | -0,45 (z -0,78) |
| R5 | +0,44 (z 0,93) | +0,18 (z 0,33) |

- s2: tiling_horizontal -0,92 (z -2,11); sonst kein Posten mit |z| >= 2 in der Gesamtsumme. Strafleiste in beiden
  Seeds bei B niedriger (floor_tiles s1 -0,68 z -1,63, s2 -0,77 z -1,76, Vorzeichen B-A).
- Plattenpunkte A-B: s1 0,35 [-0,35; 1,05], s2 0,78 [0,05; 1,51].
- Spalten/Zeilen je Partie (A / B): volle Spalten s1 1,00 / 0,98, s2 1,06 / 0,98; Spalten >= 4 s1 2,37 / 2,35,
  s2 2,33 / 2,29; volle Zeilen s1 0,10 / 0,08, s2 0,10 / 0,11; Zeilenfuellung s1 18,23 / 17,93, s2 18,21 / 17,99.
- **Laufzeit auffaellig:** 15,65 bzw. 12,49 s je Partie gegen 5,60 / 5,69 in t11 (gleiche Bauform, 14 Threads).
  Ursache UNGEPRUEFT: entweder der parametrische Block im nativen Pfad oder Last ausserhalb dieser Sitzung; nicht
  als Planungsgroesse verwenden.
- Artefakte: `evaluations/artifacts/towers_a1_t12_s{1,2}_g2-b28sN_vs_g2-b75sN_s20263101_fixed200.json`
  plus `_rounds`, `_columns`, `_plate_points`.

### Arena t13: A = g2-b28sN, B = g2-b76sN

Bauform wie t9. Waehrend der Arena lief von dieser Sitzung nichts ausser Datei-Lesezugriffen.

| Seed | Siege A / B (n = 400) | Punkte A / B | Strafleiste A / B | Margin B-A | z | wanduhr_s | s je Partie |
| --- | --- | --- | --- | --- | --- | --- | --- |
| s1 | 226 / 174 | 58,66 / 56,96 | 9,17 / 8,35 | -1,69 (SE 0,78) | -2,18 | 2278,2 | 5,70 |
| s2 | 206 / 194 | 56,93 / 56,37 | 9,56 / 8,58 | -0,56 (SE 0,73) | -0,76 | 2294,8 | 5,74 |
| gepoolt | | | | **-1,13 (SE 0,53)** | **-2,11** | | |

Verdikt `towers_arena_block_summary.py t13 g2-b76`: **VERLIERT** (80 Bloecke).

Netto-Margin je Runde B-A:

| Runde | s1 | s2 |
| --- | --- | --- |
| R1 | +0,02 (z 0,16) | -0,24 (z -1,85) |
| R2 | -0,75 (z -2,74) | -0,10 (z -0,36) |
| R3 | -1,48 (z -3,19) | -1,02 (z -2,45) |
| R4 | +0,00 (z 0,01) | +0,41 (z 0,79) |
| R5 | +0,58 (z 1,04) | +0,36 (z 0,68) |

- R3 in beiden Seeds negativ mit |z| >= 2. s1: tiling_horizontal -1,60 (z -3,66), tiling_vertical -1,73 (z -4,00).
  Strafleiste bei B in beiden Seeds niedriger (floor_tiles s1 -0,82 z -2,25, s2 -0,98 z -2,36, Vorzeichen B-A),
  wie bei t12.
- Plattenpunkte A-B: s1 0,07 [-0,70; 0,83], s2 -0,03 [-0,77; 0,71].
- Spalten/Zeilen je Partie (A / B): volle Spalten s1 1,06 / 0,98, s2 1,03 / 1,02; Spalten >= 4 s1 2,41 / 2,26,
  s2 2,33 / 2,25; volle Zeilen s1 0,07 / 0,09, s2 0,12 / 0,08; Zeilenfuellung s1 18,32 / 17,82, s2 18,22 / 17,92.
- Laufzeit wieder wie t11 (5,70 / 5,74 s je Partie), obwohl g2-b76 ebenfalls parametrisch ist. Herleitung, nicht
  geprueft: die langsame t12 lag eher an Last ausserhalb dieser Sitzung als am parametrischen Block.
- Artefakte: `evaluations/artifacts/towers_a1_t13_s{1,2}_g2-b28sN_vs_g2-b76sN_s20263101_fixed200.json`
  plus `_rounds`, `_columns`, `_plate_points`.

## Gesamt Teil 2

| Arena | Arm | Margin B-A gepoolt | z | Verdikt |
| --- | --- | --- | --- | --- |
| t12 | g2-b75 (`logistic`) | -1,05 (SE 0,58) | -1,79 | OFFEN |
| t13 | g2-b76 (`logistic2`) | -1,13 (SE 0,53) | -2,11 | VERLIERT |

g2-b77 / t14 nicht gestartet (nicht freigegeben). Einschaetzung des Nutzers auf der zweiten Maschine: g2-b77 wird
nicht gebraucht, weil weder g2-b72 (t9, verliert) noch g2-b75 (t12, offen mit negativer Margin) ueberzeugt hat.
