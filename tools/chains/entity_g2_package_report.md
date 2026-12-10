# Bericht: Paket g2-b13 / g2-b29 / g2-b14 auf der zweiten Maschine (2026-12-04 bis 2026-12-07)

Grundlage: `tools/chains/entity_g2_package_remote.md` Abschnitt 4. Alle Zahlen sind in dieser Sitzung aus den genannten
Artefakten gelesen (evaluations/artifacts/, models/manifest_train_*). Dieser Bericht wurde OHNE Rechenlast erstellt, waehrend
die Arena t6 der b65-Sitzung lief: es wurden nur JSON-Dateien gelesen. Alles liegt lokal; die Hauptmaschine holt es ueber
die Freigabe.

Konvention der Offline-Paare: diff = Referenz minus Kandidat, positiv = Kandidat besser. Policy-Val ist die Kreuzentropie
je Policy-Zeile, Brier je Zustand gegen den reinen Ausgang. KI = Datei-Bootstrap mit 1.000 Ziehungen. Arena-Konvention:
A = g2-b29sN (Zwilling), B = g2-b14sN (Chip-Gedaechtnis).

## 0. Kurzfassung

- **b13 (Eingangsskalierung)** ist offline neutral bis leicht positiv. s1: alle Felder n.s. s2: Policy +0,0125
  [+0,0109; +0,0143] und Brier R5 +0,0030 signifikant besser. Beide gegen g2-b01sN, Tessa-Val mit 150 Dateien.
  Herleitung, ungeprueft: der Unterschied s1/s2 kann am Bezugspunkt liegen (b01s1 mit ep2, b01s2 mit ep1).
- **b14 gegen b29, Arena:** s1 232:168 (p = 0,0027), s2 204:196 (p = 0,77). Gepoolt ueber 400 Paare / 800 Partien
  hat b29 eine Marge von +2,07 Punkten je Partie [+0,66; +3,48]. Das Chip-Gedaechtnis gewinnt in der Arena nicht,
  s1 verliert es deutlich.
- **b14 offline:** s1 Policy +0,0066 [+0,0043; +0,0090] besser, s2 Brier R1-4 −0,0015 [−0,0029; −0,0002]
  schlechter. Ein uneinheitliches Bild.
- **Nutzer-Entscheid 2026-12-07:** b14 wird in g3 als eigener Ast wiederholt (Abschnitt 7).

## 1. Trainings

Alle Trainings liefen auf derselben GPU: NVIDIA RTX PRO 500 Blackwell Generation Laptop GPU, gelesen per
`nvidia-smi --query-gpu=name`. Die Manifeste nennen nur `device: cuda`, **der GPU-Name steht in keinem Manifest
(Luecke)**. Alle Trainings: Code-Stand `git_commit 33af8b1`, `git_dirty true`, 8 Epochen, 16 Threads, Lader `fast`.

### 1a. epoch_history (policy_val_loss / value_val_brier je Epoche, eigener Val-Split)

| Epoche | b13s1 | b13s2 | b29s1 | b29s2 | b14s1 | b14s2 |
|---|---|---|---|---|---|---|
| 1 | 1,3500 / 0,1845 | 1,3490 / 0,1839 | 1,3514 / **0,1845** | 1,3525 / 0,1837 | 1,3548 / 0,1858 | 1,3535 / 0,1839 |
| 2 | 1,3377 / 0,1835 | 1,3401 / 0,1833 | 1,3460 / 0,1856 | 1,3457 / **0,1836** | 1,3448 / 0,1845 | 1,3487 / 0,1844 |
| 3 | 1,3421 / 0,1836 | 1,3369 / 0,1835 | 1,3438 / 0,1851 | 1,3440 / 0,1836 | 1,3493 / 0,1843 | 1,3444 / 0,1847 |
| 4 | 1,3453 / 0,1845 | 1,3397 / 0,1843 | 1,3554 / 0,1857 | 1,3550 / 0,1839 | 1,3537 / 0,1858 | 1,3559 / 0,1841 |
| 5 | 1,3533 / 0,1842 | 1,3480 / 0,1848 | 1,3703 / 0,1852 | 1,3652 / 0,1845 | 1,3769 / 0,1857 | 1,3672 / 0,1856 |
| 6 | 1,3672 / 0,1847 | 1,3625 / 0,1849 | 1,3863 / 0,1862 | 1,3838 / 0,1855 | 1,3879 / 0,1868 | 1,3924 / 0,1858 |
| 7 | 1,3807 / 0,1862 | 1,3764 / 0,1848 | 1,4053 / 0,1867 | 1,4107 / 0,1858 | 1,4120 / 0,1866 | 1,4169 / 0,1867 |
| 8 | 1,4003 / 0,1867 | 1,3948 / 0,1860 | 1,4343 / 0,1875 | 1,4317 / 0,1868 | 1,4352 / 0,1874 | 1,4342 / 0,1872 |

Fett: Brier-beste Epoche von b29. b29 geht nach Regel mit dieser Epoche in A1 und Arena.

### 1b. Gewaehlte Epoche, Laufzeit, Cache

| Arm | Epoche | Auswahl | Exit | Wanduhr s | davon Datenaufbau s | CPU s | Samples | Trainings-Cache | Val-Cache |
|---|---|---|---|---|---|---|---|---|---|
| g2-b13s1 | 2 | `arena_epoch_g2-b13s1.json`, Bezug b01s1 ep2 | 0 | 3.440,5 | 58,0 | 30.845,3 | 4.916.099 | 6efe3bdace3a | (Tessa-Val) |
| g2-b13s2 | 3 | `arena_epoch_g2-b13s2.json`, Bezug b01s2 ep1 | 0 | 2.756,6 | 32,3 | 25.821,2 | 4.916.099 | 6efe3bdace3a | (Tessa-Val) |
| g2-b29s1 | 1 | Brier-beste (Regel) | – | 15.576,2 | 13.236,6 | 29.463,8 | 3.765.301 | 3541e4c8af50 | 8488c14df2d9 |
| g2-b29s2 | 2 | Brier-beste (Regel) | – | 2.105,7 | 27,6 | 22.496,5 | 3.765.301 | 3541e4c8af50 | 8488c14df2d9 |
| g2-b14s1 | 2 | `arena_epoch_g2-b14s1.json`, Bezug b29s1 ep1 | 0 | 18.060,3 | 26,2 | 23.532,1 | 3.765.301 | dffce9005520 | 7ba1611ecfa1 |
| g2-b14s2 | 3 | `arena_epoch_g2-b14s2.json`, Bezug b29s2 ep2 | 0 | 2.111,1 | 26,4 | 22.735,9 | 3.765.301 | dffce9005520 | 7ba1611ecfa1 |

- **Exit-Code:** steht nicht im Artefakt. Er ist hergeleitet aus `verdict: "Arena-Stand gewaehlt"`, das in
  `tools/select_arena_epoch.py:136` Code 0 setzt. Die Ketten liefen danach jeweils weiter.
- **Cache-Schluessel:** belegt durch die Log-Zeile `Namenspfad: '.cache_<key>.h5' -- Schluessel <key> bestaetigt`
  im Trainingslauf. b29 und b14 nutzen je Seed denselben Monolithen, weil der Val-Split fest gezogen wird
  (`Random(20260707)`, train.py:1947). Der Schluessel steht in keinem Manifest (Luecke im Manifest, nicht im Beleg).
- **b13s1 lief unter Nebenlast,** parallel zur Arena g2-b01s1 gegen g2-b25s1. Das ist im Manifest vermerkt
  (`laufzeit.unter_nebenlast`); die Wanduhr ist keine Planungsgroesse.
- **b29s1** hat seinen Monolithen seriell gebaut: 13.236,6 s Datenaufbau. Ab s2 wurde wiederverwendet (27,6 s).
- **b14s1 Ausreisser:** 18.060,3 s gegen 2.111,1 s bei b14s2, bei gleichem Cache und Datenaufbau von 26,2 s.
  **Ursache ungeklaert.**
- **Zusaetzliches Manifest** `manifest_train_g2-b14s1_p_20261204_084522.json` ohne `epoch_history` und `laufzeit`.
  Das ist der erste b14s1-Start; er wurde auf Nutzer-Anweisung nach dem Cache-Bau beendet, weil die Maschine
  gebraucht wurde. Die Auswahlregel nimmt das juengste Manifest (`..._20261205_104034`), also das richtige.
- **Startpruefungen (Log):**
  - b29/b14: `2000 Dateien als Fenster gesetzt`.
  - b13: `2600 Dateien als Fenster gesetzt`.
  - b14 Warmstart: `Eingangsbreite 890 -> 920, 30 neue Spalten null-initialisiert ab Spalte 888`.
  - Manifest-Diffs je Seed b29 gegen b14 und s1 gegen s2: nur Name, Klasse bzw. Seed (in der Sitzung geprueft).

### 1c. Auswahlregel: Tabellen (Brier-Diff Referenz minus Kandidat, R3 / R4 / R5; KI 95 %)

Grundmenge b14: 40 g2-Val-Dateien (`data/window_entity_g2_chipmem_val.txt`). Grundmenge b13: Tessa-Val.
Bootstrap ueber Dateien mit 1.000 Ziehungen. "haelt" = in R3-R5 nicht signifikant schlechter.

- **b14s1** (Bezug b29s1 ep1):
  - Es halten ep2-5, gewaehlt ep2 (pvl 1,3448).
  - ep1 faellt in R4: −0,0040 [−0,0064; −0,0019]. ep6-8 fallen in R3.
- **b14s2** (Bezug b29s2 ep2):
  - Es halten ep2-5, gewaehlt ep3 (pvl 1,3444).
  - ep1 faellt in R5: −0,0028 [−0,0047; −0,0011]. ep6-8 fallen in R3.
- **b13s1** (Bezug b01s1 ep2): es halten ep2 und ep3, gewaehlt ep2 (pvl 1,3377).
- **b13s2** (Bezug b01s2 ep1): es halten ep1-3, gewaehlt ep3 (pvl 1,3369).

## 2. A1-Abnahme (`round_block_posttrain_<arm>.json`)

Brier je Zustand, Pruefhaelfte, Lauf "ohne_fruehstopp": Rundenblock gegen Hauptausgang desselben Checkpoints.

| Arm (Checkpoint) | R1 Block/Haupt | R2 | R3 | R4 | n je Runde R1/R2/R3/R4 | beste Epoche je Block |
|---|---|---|---|---|---|---|
| b13s1 (`_p_ep2`) | 0,2421 / 0,2424 | 0,2331 / 0,2328 | 0,2109 / 0,2110 | 0,1678 / 0,1675 | 28.520 / 33.715 / 32.918 / 31.765 | 4/2/1/4 |
| b13s2 (`_p_ep3`) | 0,2420 / 0,2426 | 0,2337 / 0,2338 | 0,2117 / 0,2119 | 0,1685 / 0,1685 | wie oben | 4/2/1/1 |
| b29s1 (`_p_ep1`) | 0,2392 / 0,2393 | 0,2250 / 0,2246 | 0,2162 / 0,2168 | 0,1700 / 0,1704 | 8.120 / 9.132 / 8.820 / 8.404 | 4/4/2/2 |
| b29s2 (`_p_ep2`) | 0,2384 / 0,2380 | 0,2244 / 0,2252 | 0,2138 / 0,2151 | 0,1663 / 0,1676 | wie oben | 4/4/2/4 |
| b14s1 (`_p_ep2`) | 0,2386 / 0,2404 | 0,2245 / 0,2240 | 0,2151 / 0,2162 | 0,1686 / 0,1680 | wie oben | 4/4/2/1 |
| b14s2 (`_p_ep3`) | 0,2381 / 0,2387 | 0,2243 / 0,2246 | 0,2190 / 0,2192 | 0,1681 / 0,1673 | wie oben | 4/3/3/2 |

KIs je Runde stehen im Artefakt (`result_check_half`).

**Auffaelligkeit, ungeprueft:** in den b29/b14-Artefakten beschreibt der Text `grundmenge` die "Pruefhaelfte des
Tessa-Val-Satzes (75 von 150 Dateien)". Das Feld `n` nennt dagegen `val_files 40, check_files 20`, und der Val-Cache
ist der g2-Chipmem-Cache (`7ba1611ecfa1` bzw. `8488c14df2d9`). Der Begleittext ist vermutlich fest verdrahtet; das
habe ich im Code nicht nachgesehen.

## 3. Paritaeten (`entity_native_margin_parity_<arm>.json`)

Alle sechs Paritaeten sind **bestanden**.

- Grundmenge: n = 600 Zustaende (493 Drafting, 107 Tiling), aus Records von `data/selfplay_g1-b58-policy_*.pkl`,
  hoechstens 12 je Datei.
- Toleranz: 1e-3 absolut je Ausgabewert.
- Groesste Abweichung je Arm, ueber alle Koepfe:

| Arm | groesste Abweichung (policy-Logit) | value |
|---|---|---|
| b13s1 | 2,48e-5 | 2,0e-6 |
| b13s2 | 3,43e-5 | 2,5e-6 |
| b29s1 | 2,67e-5 | 1,9e-6 |
| b29s2 | 2,67e-5 | 2,2e-6 |
| b14s1 | 2,67e-5 | 1,7e-6 |
| b14s2 | 3,43e-5 | 2,3e-6 |

Native Netzbeschreibung b14: `flach=920`.

## 4. Offline-Vergleiche

### 4a. b13 gegen g2-b01sN

Tessa-Val, `b13sN_vs_b01_tessa_eval.json`, Paare `b13sN_vs_b01_pairs_{all,checkhalf}.json`.

| | Policy-Val | Brier R5 | Brier R1-4 | Brier alle |
|---|---|---|---|---|
| s1 alle (150 Dateien) | +0,0000 [−0,0004; +0,0003] | −0,0002 [−0,0007; +0,0003] | −0,0002 [−0,0006; +0,0002] | −0,0002 [−0,0005; +0,0001] |
| s1 Pruefhaelfte (75) | −0,0000 [−0,0005; +0,0004] | −0,0004 [−0,0013; +0,0004] | −0,0002 [−0,0007; +0,0004] | −0,0002 [−0,0007; +0,0003] |
| s2 alle (150) | **+0,0125 [+0,0109; +0,0143]** | **+0,0030 [+0,0012; +0,0046]** | −0,0001 [−0,0011; +0,0008] | +0,0004 [−0,0006; +0,0013] |
| s2 Pruefhaelfte (75) | **+0,0122 [+0,0097; +0,0145]** | **+0,0040 [+0,0017; +0,0063]** | −0,0002 [−0,0016; +0,0011] | +0,0005 [−0,0009; +0,0018] |

Verglichene Checkpoints: s1 b01s1 (ep2) gegen b13s1 (ep2); s2 b01s2 (ep1) gegen b13s2 (ep3), laut `checkpoints[].meta.epochs`.

### 4b. b14 gegen b29 (40 g2-Val-Dateien; Pruefhaelfte 20)

| | Policy-Val | Brier R3 | Brier R4 | Brier R5 | Brier R1-4 | Brier alle |
|---|---|---|---|---|---|---|
| s1 alle | **+0,0066 [+0,0043; +0,0090]** | +0,0002 [−0,0029; +0,0030] | −0,0018 [−0,0046; +0,0010] | **+0,0023 [+0,0003; +0,0046]** | −0,0007 [−0,0022; +0,0009] | −0,0002 [−0,0016; +0,0013] |
| s1 Pruefh. | **+0,0055 [+0,0018; +0,0090]** | +0,0007 [−0,0027; +0,0042] | −0,0003 [−0,0047; +0,0040] | +0,0021 [−0,0010; +0,0054] | +0,0004 [−0,0013; +0,0022] | +0,0006 [−0,0009; +0,0023] |
| s2 alle | +0,0014 [−0,0016; +0,0045] | −0,0026 [−0,0056; +0,0006] | −0,0023 [−0,0049; +0,0004] | −0,0003 [−0,0029; +0,0022] | **−0,0015 [−0,0029; −0,0002]** | **−0,0013 [−0,0025; −0,0001]** |
| s2 Pruefh. | +0,0020 [−0,0030; +0,0066] | **−0,0046 [−0,0094; −0,0005]** | −0,0035 [−0,0070; +0,0006] | +0,0008 [−0,0029; +0,0043] | **−0,0020 [−0,0041; −0,0003]** | **−0,0015 [−0,0033; −0,0001]** |

Val-Auswertungen: `g2-b{29,14}sN_g2val_eval.json`. Ihr `selfcheck` steht auf `not_applicable`, weil die
Checkpoint-Version des A1-Netzes (`g2-b29s1`) nicht der Manifest-Version (`g2-b29s1_p`) entspricht. Die
Selbstpruefung des Werkzeugs habe ich separat auf `alphazero_g2-b29s1_p_ep1.pth` gefahren: alle vier Felder
abs_diff 0,0, `value_val_loss` 4,220286 (siehe Abschnitt 6).

## 5. Arena g2-b29sN (A) gegen g2-b14sN (B)

Aufbau: `paired_gating.py`, 400 Sims je Seite, c_puct 1,5, 14 Threads, `MOSAIC_ENTITY_NATIVE=1`, feste 200 Paare, SPRT
p0 0,5 / p1 0,65 / alpha = beta = 0,05 mitgeschrieben.

| | s1 (Seed 20261411) | s2 (Seed 20261421) |
|---|---|---|
| Siege A:B (400 Partien) | 232:168 | 204:196 |
| Paare A-Sweep / B-Sweep / Split | 70 / 38 / 92 | 55 / 51 / 94 |
| McNemar p | 0,0027 | 0,771 |
| `mean_pair_diff` [KI] | +0,320 [+0,121; +0,519] | +0,040 [−0,162; +0,242] |
| SPRT-LLR am Ende / erste Beruehrung | +4,81 / Paar 75 (b29s1) | −3,76 / Paar 45 (H0) |
| Wanduhr s / s je Partie | 3.733,4 / 9,33 (2 Segmente) | 2.320,2 / 5,80 |
| Unvollstaendige Partien / Bloecke | 0 / 0 von 40 | 0 / 0 von 40 |

Laufzeit von s1: das zweite Segment ab Block 30 (862,5 s) lief unter Nebenlast, naemlich dem Chip-Self-Play mit
4 Threads. Die Laufzeit gilt deshalb als **gebremst** und ist keine Planungsgroesse.

### 5a. Margins, gepoolt

Einheit: Punkte je Partie, A minus B. Grundmenge: Paare (je zwei Partien mit getauschten Seiten). KI: 1,96·SE ueber
die Paare. Quelle: `per_pair_scores` beider Artefakte, mit `plate_points_b14_*` (`gepaart.felder.punkte`) gegengeprueft.

| | n Paare | Marge b29 minus b14 je Partie | Siege je Partie A minus B |
|---|---|---|---|
| s1 | 200 | +2,43 [+0,44; +4,42] | +0,16 [+0,06; +0,26] |
| s2 | 200 | +1,72 [−0,28; +3,72] | +0,02 [−0,08; +0,12] |
| **gepoolt** | **400** | **+2,07 [+0,66; +3,48]** | **+0,09 [+0,02; +0,16]** |

Zum Pooling: hier ist die Marge die Punktedifferenz der beiden Seiten in derselben Partie. Das Feld `marge` in
`plate_points` (+4,86 bzw. +3,44) ist eigene Marge minus gegnerische Marge, also dieselbe Groesse doppelt gezaehlt.
Das Pooling nimmt beide Seeds als gleichartige Paare und modelliert die Seed-Streuung nicht. s1 und s2 liegen aber
mit ihren KIs ueberlappend.

**ABORTED-Teilstueck bei s1:** `paired_g2-b29s1_vs_g2-b14s1_s20261411_ABORTED.json`.
- Was passiert ist: der Laptop ist auf Akku eingeschlafen. Block 30 (Seed 49261411) enthielt 5 unvollstaendige
  Partien (`abort_reason: hang_alarm`), gewertet waren bis dahin 145 Paare in 29 Bloecken.
- Fortsetzung: per `--resume` ab Block 30.
- Endartefakt: 200 Paare mit 200 eindeutigen `pair_index` (0-199), 0 unvollstaendige Bloecke, keine Partie mit
  `completed false`. Das Teilstueck ist nicht doppelt gezaehlt.
- Das ABORTED-Artefakt bleibt nur als Beleg liegen. Seine Wanduhr von 20.759,9 s enthaelt den Schlaf.

### 5b. Sechs Standard-Kennzahlen

Grundmenge: Bretter je Modell, n = 400 je Seite und Seed. Gepaart = A minus B ueber 200 Paare, Einheit je Partie.
Quellen: `arena_columns_b14_g2-b14sN_*.json` (Verdikt GRUEN in beiden Seeds; 400 von 400 replayt, 0 divergiert) und
`plate_points_b14_g2-b14sN_*.json`.

| Kennzahl | b29s1 | b14s1 | b29s2 | b14s2 |
|---|---|---|---|---|
| 1 Reihen: Fuellung Summe / volle Zeilen | 18,04 / 0,080 | 18,00 / 0,075 | 18,10 / 0,108 | 17,68 / 0,068 |
| 1 lange Reihen vollendet / begonnen | 3,21 / 4,26 | 3,17 / 4,19 | 3,16 / 4,23 | 3,15 / 4,27 |
| 2 volle Spalten (±KI) | 0,998 (±0,074) | 0,923 (±0,075) | 0,923 (±0,075) | 0,858 (±0,072) |
| 2 Spalten >= 4 / >= 3 / max. Hoehe | 2,34 / 3,32 / 5,69 | 2,39 / 3,33 / 5,62 | 2,32 / 3,37 / 5,63 | 2,29 / 3,25 / 5,60 |
| 3 Strafleiste (Strafpunkte je Partie) | 8,92 | 9,45 | 9,17 | 9,21 |
| 4 Plattenpunkte (Summe) | 8,64 | 8,40 | 8,09 | 8,07 |
| 5 eigene Punkte | 57,34 | 54,91 | 55,31 | 53,60 |
| 6 Marge zum Gegner | +2,43 | −2,43 | +1,72 | −1,72 |

Gepaart, A minus B, je Partie (KI 95 %):

| Feld | s1 | s2 |
|---|---|---|
| Punkte | +2,43 [+0,44; +4,42] | +1,72 [−0,28; +3,72] |
| Platten | +0,24 [−0,44; +0,92] | +0,02 [−0,78; +0,82] |
| Strafleiste (boden) | −0,53 [−1,41; +0,36] | −0,04 [−0,86; +0,78] |
| Plazierung (Tiling-Punkte) | +1,05 [−0,39; +2,49] | **+1,86 [+0,46; +3,26]** |
| Kuppel-Boni | +0,12 [−0,28; +0,52] | +0,37 [−0,06; +0,79] |

Je Kriterium (gepaart, nur Paare mit beidseitig aktivem Kriterium, n Paare in Klammern): in beiden Seeds ist
kein Kriterium signifikant.

| Kriterium | s1 | s2 |
|---|---|---|
| Vertikale Reihen | +1,03 [−0,15; +2,20] (75) | +0,49 [−0,73; +1,71] (78) |
| Mehrfarbige Felder | −0,41 [−1,24; +0,42] (80) | −0,88 [−1,85; +0,10] (66) |
| Eckplatten | +0,52 [−0,27; +1,30] (63) | −0,49 [−1,24; +0,27] (75) |
| Spezialfelder | −0,41 [−1,05; +0,24] (74) | +0,26 [−0,47; +0,98] (82) |
| Diagonale Reihen | −0,06 [−0,53; +0,40] (82) | +0,34 [−0,14; +0,81] (74) |
| Horizontale Reihen | −0,04 [−0,22; +0,13] (68) | +0,15 [−0,05; +0,34] (83) |
| Farbenreiche Reihen | +0,07 [−0,11; +0,26] (81) | +0,03 [−0,13; +0,19] (67) |
| Aeussere Felder | +0,05 [−0,26; +0,36] (77) | +0,00 [−0,27; +0,27] (75) |

Gemeinsames Muster in beiden Seeds, gelesen und nicht getestet: b29 hat mehr volle Spalten (+0,075 bzw. +0,065
je Partie) und mehr Tiling-Punkte. Die Plattenpunkte sind gleich. Der Punktevorsprung kommt also aus der Plazierung,
nicht aus der Endwertung.

## 6. Abweichungen, Kopien, lokale Aenderungen

- **Stand geholt** per `git fetch` von M: plus Fast-Forward auf `33af8b1`, ohne `git pull`. Auf diesem Stand liefen
  alle Trainings (`git_commit` im Manifest). Der Klon steht inzwischen auf `7f0497b`; dieser Stand kommt aus einer
  anderen Sitzung, nicht aus diesem Paket.
- **Aus M: kopiert, hashgleich geprueft:**
  - `models/alphazero_g2-b01s1_p_ep2.pth` (SHA256 FE6DC1F5...).
  - `models/frozen_heuristics/hv4_anchor`: Manifest, Spec, Wheel und golden_probe, 5 Dateien. Die venv der
    Hauptmaschine ist nicht kopiert, sondern lokal neu angelegt.
- **Anker-Invarianz nach dem Wheel-Bau (2026-12-04): beide Modi GRUEN.** Je 1.763 Schritte sind Feld fuer Feld
  identisch.
  - Artefakte: `anchor_drift_live_wheel_20261204_remote.json` (13,7 s) und `anchor_conservation_20261204_remote.json`
    (10,2 s).
  - Die Dateien `anchor_v2_*_20261207_second_machine.json` von 18:38 stammen nicht aus diesem Paket.
- **Startmarke:** `2026-12-04T02:46:05 b28-Kette beendet: OK`. Das Paket startete erst danach.
- **Nebenlast:**
  - b13s1-Training lief parallel zur Arena g2-b01s1 gegen g2-b25s1 (GPU plus CPU, nach docs/working_rules.md erlaubt).
  - Das zweite Segment der s1-Arena lief neben dem Chip-Self-Play (4 Threads) und dem Chip-Vergleich. Der Nutzer
    hatte den parallelen Messteil ausdruecklich erlaubt.
  - Nach CLAUDE.md (Stand 2026-12-05) verfaelscht Nebenlast die Partien dieser Arena-Bauform nicht, nur die Laufzeit.
- **Laptop-Schlaf (Akku) etwa 17:08-22:06 am 2026-12-05:** Abbruch der s1-Arena und `--resume` (siehe 5a).
  Im Chip-Self-Play wurde 1 Partie abgebrochen und ausgefiltert.
- **Lokale Aenderung, nicht committet: `tools/checkpoint_val_eval.py`.** Muss auf die Hauptmaschine uebernommen werden.
  - Problem: das Werkzeug baute `LossSetup` ohne `margin_dist`. Bei Margin-Netzen lief `value_val_loss` dadurch
    durch den MSE-Zweig (0,1416 statt 4,2203), und die Selbstpruefung schlug fehl.
  - Aenderung: Rezept-Defaults `margin_target`, `value_target_lambda_by_round` und `margin_k_range` wie in train.py.
    `margin_dist` wird gesetzt. Der Val-Datensatz bekommt `prepare_margin_side_mix` wie train.py, und
    `per_file_pass` wirft die Zusatzspalte ab.
  - Beleg: auf b29s1 ep1 sind alle vier Selbstpruefungsfelder abs_diff 0,0.
  - Vom Nutzer freigegeben ("Ja, ergaenzen").
- **Mein Laufzeit-Fehler:** fuer die s2-Arena hatte ich etwa 66 min geschaetzt (von s1-Segment 1: 2.870,9 s fuer
  145 Paare). Gemessen waren 2.320,2 s; die Schaetzung lag daneben.

## 7. Nebenbefund und Nutzer-Entscheide

**Sichtpruefung Chip-Block** (Grundmenge: Records, beide Seiten, je Runde; Einheit: Blockwert normiert auf den vollen
Vorrat je Art):
- Verglichen wurden 50 Self-Play-Partien von b14s1 (9.948 Records, 1 abgebrochene Partie ausgefiltert) mit einer
  Korpus-Stichprobe aus 60 Dateien (115.367 Records).
- Alle Werte liegen in [0, 1]. Der verdeckte Block entspricht dem Korpus.
- Die Summe der ausgegebenen Chips ist im Self-Play kleiner: R3 1,22 gegen 1,76, R4 2,82 gegen 3,58, R5 5,18 gegen
  5,50. Vor allem die Spalten 22, 28 und 19.
- Im Code ist kein Defektpfad gefunden.
- Der Gegenlauf mit b29 fehlt (Luecke). Ob die Zurueckhaltung von b14 kommt oder vom Netz-Self-Play allgemein, ist
  offen.
- Skript und Ergebnis liegen nur im Scratchpad der Sitzung (`chip_block_compare.py/.json`), nicht im Baum.

**Nutzer-Entscheid 2026-12-07: b14 wird in g3 als eigener Ast wiederholt.** Grund: auf g1-b58-Daten (Lehrer ohne
Chip-Block) ist die Frage "hilft das Gedaechtnis" nicht beantwortbar. Seed 2 dieses Pakets lief trotzdem zu Ende.

**Nutzer-Thema fuer die Netz-Tiling-Kette / g3 (2026-12-07):**
- Ausgangslage: heute enden Drafting-Sims am pseudo-terminalen Blatt (`net_mcts.rs:4643`,
  `terminal = state.phase != Phase::Drafting`).
- Vorschlag: Drafting-Sims laufen an der Tiling-Grenze derselben Runde mit S1-Priors in das EIGENE Tiling weiter,
  statt dort zu enden.
- Die Minisuche (S2) uebernimmt diesen Teilbaum beim echten Tiling-Beginn als Startstand (Tree Reuse, g3 Ast U).
  So stimmen Vorhersage und gespieltes Tiling ueberein.
- Das Tiling hat keinen Zufall und nur eigene Zuege (engine_manual Phase 2). Gegner-Tiling zaehlt nur fuer dessen Wert.
- Voraussetzungen: S1, ein Spec-Knopf mit Default aus, Anker-Invarianz nach dem Bau.
- Nicht verwechseln mit Variante B (Rundenuebergang, PREREG_round_transition_search_sampling par.17.9, negativ auf
  Tessa-WDL).

## 8. Luecken (nicht gefuellt)

- Der GPU-Name steht in keinem Manifest. Er ist nur per nvidia-smi in dieser Sitzung belegt.
- Die Cache-Schluessel stehen in keinem Manifest. Sie sind nur per Log-Zeile belegt.
- Die Exit-Codes der Epochenwahl sind nicht im Artefakt. Sie sind aus dem Verdikt hergeleitet.
- Die Ursache des b14s1-Laufzeitausreissers ist ungeklaert.
- Der b29-Gegenlauf zur Chip-Sichtpruefung fehlt.
- Der `grundmenge`-Text der b29/b14-round_block-Artefakte widerspricht ihrem `n`-Feld (Abschnitt 2); ungeprueft.
