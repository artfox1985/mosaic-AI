# Bericht: dritter Seed g2-b25s3 -> g2-b28s3 / g2-b87s3, Arena t18 (zweite Maschine, 2026-12-10)

Auftrag: `tools/chains/entity_g2_b87_seed3_remote.md`, Fassung 07:40 von der Freigabe der Hauptmaschine
(Sicherung ausserhalb des Repos, SHA-256 `B4E57864...`). Ausgefuehrt nach dem Startsignal der Hauptsitzung
(2026-12-10, nach g2-stage23). Kein Verdikt in diesem Bericht (Abschnitt 6 der Anleitung).

## 1. Git-Stand, Wheel, Umgebung

- Vorspulen (Abschnitt 2.1, Nutzer-Freigabe ueber die Hauptsitzung): Blocker wie vorhergesagt.
  - `models/entity_g2_b07.recipe.json`: `git hash-object` = `13bb5503...` = Blob in `be26f1cb` -> entfernt.
  - `tools/build_window_entity_g2_b07.py`: `df71d847...` = Blob in `be26f1cb` -> entfernt.
  - `tools/chains/entity_g2_stage3_a1.ps1`: lokal `de74f99a...`, in `be26f1cb` `fd0c206c...` (nicht bytegleich, erwartet)
    -> umbenannt in `entity_g2_stage3_a1.ps1.korrektur6a`.
  - `git merge --ff-only be26f1cb`: Fast-forward `01c7e0b..be26f1c`, Exit 0; `git rev-parse --short HEAD` = `be26f1c`.
  - Lokal geaendert und stehengelassen: `evaluations/arena_trends.csv`, `models/entity_g2_generation.recipe.json`,
    `tools/checkpoint_val_eval.py`, `tools/probes/round_block_probe.py` (6a), `CLAUDE.md`.
- Anleitungsfassung: `be26f1cb` enthaelt eine AELTERE Fassung von `entity_g2_b87_seed3_remote.md` als die Fassung
  07:40 (Unterschied nur in Abschnitt 2.1/2.2 und dem Abschnitt 8 "Danach"; Abschnitte 3-7 gleich, geprueft per
  `git diff --no-index --ignore-cr-at-eol`). Gearbeitet wurde nach 07:40.
- Die vier Ketten-/Auswertungsdateien (`entity_g2_b28_remote.ps1`, `entity_g2_b87.ps1`,
  `entity_g2_towers_a1_arena.ps1`, `towers_arena_block_summary.py`) sind im Arbeitsbaum blob-gleich zu `be26f1cb`
  (`git hash-object` gegen `git rev-parse be26f1cb:<pfad>`). Kopiert wurde nichts.
- Wheel NICHT neu gebaut: `mosaic_rust.cp314-win_amd64.pyd` 28.151.296 Bytes, Stand 2026-12-08 09:15:14 (wie bei t17).
- Keine `MOSAIC_*`-Variablen in der Shell vor dem Start (`Get-ChildItem env:` leer).
- Python: pythoncore-3.14-64 (Install Manager), wie seit dem Alias-Vorfall bei t17.
- Nebenlast: waehrend aller Laeufe keine. Zwischen den Schritten liefen nur kurze Lese-Pruefungen (Hashes,
  JSON-Felder, ein `torch.load` des ep1-Checkpoints). K8a-Artefakt: `gebremst` false.

## 2. Abweichung: Aktionsraum im Trainings-Manifest (415 -> 451)

Der vorgeschriebene Diff gegen `models/manifest_train_g2-b25s1_p_20261203_163844.json` zeigte ausser
`cli_args.name`/`cli_args.seed` (und den erwarteten Feldern git_commit, run_timestamp, version, epoch_history,
laufzeit) zwei weitere Unterschiede:

| Feld | g2-b25s1/s2 | g2-b25s3 |
|---|---|---|
| `engine_config.num_actions` | 415 | 451 |
| `engine_config.contract_hash` | `0977bda618894b9d` | `38924f14344daf15` |

`mosaic_env` gleich. Gemeldet an die Hauptsitzung, Training lief weiter (schreibt nur neue Dateien).

Herleitung, dass das NETZ davon nicht betroffen ist (alles gelesen, keine Rechenlast):

- `engine_config` im Manifest stammt aus `mosaic_rust.engine_config_json()` (`train_manifest.py:119-126`,
  eingetragen `:276`) und beschreibt den Engine-Vertrag des installierten Wheels, nicht das Netz.
- Der Wechsel liegt in Commit `049e44d` ("S1 Netz-Tiling", 36 Zell-IDs 415..450 hinten an den Aktionsraum).
  Alle `models/manifest_train_g2-*.json` bis `b1fae840` tragen 415/`0977...`, ab `33af8b1f` alle 451/`3892...`
  (auch g2-b07 auf dieser Maschine).
- Die Netzbreite nimmt `train.py` aus `config.NUM_ACTIONS = 415` (`config.py:85`; `train.py:3008/3047/3058`).
- Gegenprobe Checkpoints: `alphazero_g2-b25s1_p.pth` traegt `num_actions` 415; `alphazero_g2-b25s3_p_ep1.pth`
  traegt `num_actions` 415, `policy_head.2.weight` (415, 256) (von der Hauptsitzung als Haltepunkt verlangt).
- (a) Trainingsziele: der Cache `data/.cache_ff513b06368d.h5` (Stand 2026-12-03 14:44, vor `049e44d` 16:46) hat
  `policies` mit Form (4.916.099, 415) float16 (Grundmenge: Positionen des Caches). Spalten 415..450 existieren nicht.
- (b) A1/Spiel: ONNX-Ausgang `policy` = [batch, 415] bei g2-b28s1/s2 und g2-b87s1/s2 (`_leafeu.onnx`, Graph
  gelesen); fuer s3 meldet der native Pfad `policy=415` (Paritaetslauf und Arena-Log). Die S1-Zellwahl greift nur
  bei gesetztem Spec-Feld `tiling_policy` UND Policy-Breite >= 451 (`net_mcts.rs:114-126`,
  `net_supports_tiling_policy`); die Specs g2-b25s1/b28s1/b87s1 setzen `tiling_policy` nicht.
- Ungeprueft: ob der Vertragswechsel sonst Merkmale aendert; `input_size` ist in beiden Manifesten 888
  (Netz-Eingang 890 wegen `MOSAIC_MARGIN_NOW_BOOKED`, wie bei s1/s2).

Freigabe der Hauptsitzung danach: "Fahr Seed 3 nach dem Training ganz normal weiter".

Zweite Pruefung (nicht verlangt, Nebenbefund): die lokal geaenderten `round_block_probe.py` und
`checkpoint_val_eval.py` wirken auf A1 nicht. `round_block_probe.py`: neuer Parameter `--base-epochs`, Default
`None` = Bestandsverhalten. `checkpoint_val_eval.py`: A1 nutzt daraus nur `file_row_ranges`, `rel`,
`resolve_env_and_recipe` (`round_block_probe.py:1108`); das Rezept-Dict aus `resolve_env_and_recipe` wird verworfen
(`_`), die uebrigen Aenderungen liegen in `per_file_pass`/`main`, die A1 nicht aufruft.

## 3. g2-b25s3 (Grundnetz)

`python -X utf8 -u train.py --recipe models/entity_g2_b25.recipe.json --class base --name g2-b25s3_p --seed 3`,
Start 01:39, Ende 02:17.

Log-Pruefzeilen (alle vorhanden, wortgleich):
- `2600 Dateien als Fenster gesetzt (von 3554 im Ordner).`
- `Val-Split aus 200 von 2600 Kandidaten gezogen (40 Val-Dateien)`
- `Namenspfad: '.cache_ff513b06368d.h5' -- Schluessel ff513b06368d bestaetigt.`

Zusaetzlich im Log: `Cache-Umgebung weicht ab (MOSAIC_*-Fingerabdruck): MOSAIC_VAL_POOL: Cache='<nicht gesetzt>'
jetzt='^selfplay_g1-b58-policy_'`. Ob s1/s2 dieselbe Warnung hatten: UNGEPRUEFT (Logs nicht auf dieser Maschine).

`epoch_history` (Manifest `models/manifest_train_g2-b25s3_p_20261210_013921.json`; Grundmenge 40 Val-Dateien,
82.413 Zuege):

| Epoche | lr | policy_val_loss | value_val_brier | value_val_loss |
|---|---|---|---|---|
| 1 | 5,00e-05 | 1,3169 | 0,18302 | 4,2235 |
| 2 | 4,91e-05 | 1,2964 | 0,18507 | 4,2302 |
| 3 | 4,67e-05 | 1,2861 | 0,18543 | 4,2393 |
| 4 | 4,27e-05 | 1,2824 | 0,18671 | 4,2579 |
| 5 | 3,75e-05 | 1,2763 | 0,18974 | 4,2899 |
| 6 | 3,15e-05 | 1,2777 | 0,19015 | 4,3245 |
| 7 | 2,50e-05 | 1,2764 | 0,19085 | 4,3669 |
| 8 | 1,85e-05 | 1,2763 | 0,19277 | 4,4034 |

Laufzeit (Manifest): wanduhr_s 2265,6, cpu_s 25.676,8, threads 16, cuda, Datenaufbau 33,7 s, 8 Epochen,
4.916.099 Samples. Zum Vergleich g2-b25s1: 2607,6 s (Manifest s1). `alphazero_g2-b25s3_p_ep2.pth` liegt vor.

## 4. g2-b28s3 (A1 auf Epoche 2)

`models/g2-b25s3.spec.json` als Kopie von `g2-b25s1.spec.json` (Hash gleich), dann
`& .\tools\chains\entity_g2_b28_remote.ps1 -Seed 3 -NoArena -NoOffline`, 02:17:43 bis 02:26:00.

- A1: 4 Epochen, beste Epoche je Block R1-R4 = 4, 4, 1, 1. Laufzeit `round_block_posttrain_g2-b28s3.json`:
  wanduhr_s 461,0, cpu_s 4863,9, threads 16.
- Paritaet `entity_native_margin_parity_g2-b28s3.json`: `bestanden` true (600 Zustaende, max_abs policy 3,2e-5,
  value 2,7e-6).
- Spec `g2-b28s3.spec.json` = `g2-b25s3.spec.json` (bytegleich).

## 5. g2-b87s3

`& .\tools\chains\entity_g2_b87.ps1 -Seed 3 -DryRun` (Plan: Stufe 1 `round_margin` b = 30 -> `g2-b87s3_r`, Stufe 2
`round_dist_convolved` mit Formlehrer `alphazero_g2-b28s3.pth`, Export eu, Paritaet, Spec-Kopie), dann ohne
`-DryRun`, 02:26:45 bis 02:42:15, Wanduhr laut Kette 909 s.

- Stufe 1 `g2-b87s3_r`: beste Epoche je Block 4, 4, 4, 4; wanduhr_s 367,7, cpu_s 3752,6.
- Stufe 2 `g2-b87s3`: beste Epoche je Block (`_epoch_per_block`) R1-R4 = 4, 4, 1, 2; wanduhr_s 505,0, cpu_s 5317,3.
- Paritaet `entity_native_margin_parity_g2-b87s3.json`: `bestanden` true.
- Spec `g2-b87s3.spec.json` = `g2-b28s3.spec.json` (bytegleich).

### Brier und Steigung je Runde (Feld `result_check_half.fruehstopp_je_block`)

Grundmenge: Pruefhaelfte des Tessa-Val-Satzes (75 von 150 Dateien), Zeilen je Runde: R1 28.520, R2 33.715,
R3 32.918, R4 31.765. Einheit: Brier = quadratischer Fehler V_P gegen Ausgang (0/1) je Zustand; Steigung = eu-Steigung.
"Block" = Rundenblock-Ausgang, "Haupt" = Hauptausgang desselben Netzes, Differenz Block minus Haupt mit 95-%-KI.

| Arm | Runde | Brier Block | Brier Haupt | Diff [KI] | Steigung Block | Steigung Haupt | Diff [KI] |
|---|---|---|---|---|---|---|---|
| g2-b28s3 | R1 | 0,24150 | 0,24297 | -0,00146 [-0,00295; +0,00002] | 0,843 | 0,706 | +0,137 [+0,065; +0,203] |
| g2-b28s3 | R2 | 0,23402 | 0,23459 | -0,00057 [-0,00166; +0,00061] | 0,709 | 0,716 | -0,007 [-0,022; +0,008] |
| g2-b28s3 | R3 | 0,21135 | 0,21259 | -0,00124 [-0,00267; +0,00019] | 0,842 | 0,817 | +0,025 [+0,012; +0,038] |
| g2-b28s3 | R4 | 0,16943 | 0,16930 | +0,00013 [-0,00087; +0,00103] | 0,917 | 0,908 | +0,010 [+0,005; +0,014] |
| g2-b87s3 | R1 | 0,24110 | 0,24297 | -0,00187 [-0,00403; +0,00038] | 0,845 | 0,706 | +0,139 [+0,049; +0,227] |
| g2-b87s3 | R2 | 0,23144 | 0,23459 | -0,00315 [-0,00514; -0,00122] | 0,813 | 0,716 | +0,097 [+0,059; +0,131] |
| g2-b87s3 | R3 | 0,21044 | 0,21259 | -0,00215 [-0,00399; -0,00039] | 0,897 | 0,817 | +0,080 [+0,060; +0,100] |
| g2-b87s3 | R4 | 0,16938 | 0,16930 | +0,00008 [-0,00179; +0,00202] | 1,011 | 0,908 | +0,103 [+0,094; +0,112] |

## 6. Arena t18 (g2-b28s3 = A gegen g2-b87s3 = B)

`& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t18 -A g2-b28s3 -B g2-b87s3 -Seed 3`, 02:42:38 bis 03:20:31.
Beide als "gemeinsames Netz" erkannt, Paritaet aus den Artefakten oben, Specs gleich. 200 Paare feste Laenge @400,
Bloecke a 5 Paare, Seed 20263101, nativ, 14 Threads, sequential. Kein Abbruch, kein Resume.

Ergebnis (Arena-Log): g2-b28s3 186:214 g2-b87s3 (400 Partien, 200 Paare); informative Paare A-Sweep 39, B-Sweep 53,
Split 108; Paar-Vorzeichentest p = 0,1750 (Bericht-Statistik); SPRT nur mitgeschrieben (End-LLR -8,672).

Laufzeit (Arena-Artefakt): wanduhr_s 2270,8, cpu_s 10.314,3, threads 14, s_je_partie 5,68. Nicht gebremst.

### Blockzusammenfassung, wortgleiche Ausgabe

`python -X utf8 tools/probes/towers_arena_block_summary.py t17 g2-b87 --extra t18:3`

Einheit: Margin je Partie B-A = (Summe B-Punkte minus Summe A-Punkte je Paar)/2, Mittel ueber Blockmittel,
SE/z ueber Bloecke (wie im t17-Bericht hergeleitet).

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
Seed 3: n = 200 Paare = 40 Bloecke, Margin je Partie B-A 2.17 SE 0.92 z 2.34 | wanduhr_s 2270.8 s_je_partie 5.68
    net Runde 1: 0.67 z 5.82
    net Runde 2: 1.10 z 3.25
    net Runde 3: 0.01 z 0.03
    net Runde 4: 1.00 z 1.96
    net Runde 5: -0.31 z -0.59
    net Runde all: 2.47 z 2.90
    tiling_horizontal Runde all: 0.65 z 1.61
    tiling_vertical Runde all: 0.70 z 1.64
    special_points Runde all: -0.13 z -0.60
    floor_tiles Runde all: -0.48 z -1.39
    g2-b28s3: volle_spalten 0.97 spalten_max_hoehe=5.66 spalten_ge4=2.35 spalten_ge3=3.42 zeilen_voll=0.10 zeilen_fuellung_summe=18.28 spezialfelder_belegt=1.50 punkte=56.33 strafleiste_gesamt=9.43
    g2-b87s3: volle_spalten 0.99 spalten_max_hoehe=5.67 spalten_ge4=2.30 spalten_ge3=3.35 zeilen_voll=0.13 zeilen_fuellung_summe=18.18 spezialfelder_belegt=1.35 punkte=58.49 strafleiste_gesamt=8.95
    Plattenpunkte A-B 0.30 [-0.39; 0.99]
gepoolt: 120 Bloecke, Margin je Partie B-A 1.62 SE 0.48 z 3.34 -> TRAEGT
```

Das "TRAEGT" ist die eingebaute Schwelle des Skripts (gepoolt z >= 2), kein Verdikt dieses Berichts.

### Die sechs Standard-Kennzahlen, Seed 3 (je Seite, Grundmenge 400 Bretter je Modell)

1. Reihenauslastung: `zeilen_fuellung_summe` A 18,28 / B 18,18, `zeilen_voll` 0,10 / 0,13 je Brett. Drafting-Zuege
   B-A je Brett ueber die Partie (rounds-Artefakt, z ueber 40 Bloecke): Reihe 1-3 +0,35 (z 3,52), Reihe 4-6 -0,27
   (z -2,11), direkt Strafleiste -0,27 (z -2,53); im Drafting vollgemachte Musterreihen +0,03 (z 0,30).
2. Spaltenauslastung: volle Spalten 0,975 / 0,990 je Brett (n = 400), max. Spaltenhoehe 5,66 / 5,67,
   Spalten >= 4 2,35 / 2,30, >= 3 3,42 / 3,35.
3. Strafleistenauslastung: Strafleiste gesamt 9,43 / 8,95 je Brett; Rundenstrafe B-A -1,35 (z -3,39), Steine auf
   der Strafleiste B-A -0,48 (z -1,39), davon R2 -0,57 (z -2,95); Startspielerstein B-A -0,43 je Partie (z -5,72).
4. Punkte je Wertungsplatte (Mittel ueber Bretter mit aktivem Kriterium, (n) = Bretter):

   | Kriterium | g2-b28s3 | g2-b87s3 | gepaart A-B [95-%-KI] (nPaare) |
   |---|---|---|---|
   | Diagonale Reihen | 0,54 (168) | 0,77 (168) | -0,238 [-0,733; +0,257] (84) |
   | Eckplatten | 8,93 (136) | 9,12 (136) | -0,184 [-0,968; +0,600] (68) |
   | Farbenreiche Reihen | 0,21 (156) | 0,15 (156) | +0,051 [-0,138; +0,240] (78) |
   | Horizontale Reihen | 0,36 (140) | 0,36 (140) | +0,000 [-0,261; +0,261] (70) |
   | Mehrfarbige Felder | 6,00 (122) | 4,59 (122) | +1,410 [+0,456; +2,364] (61) |
   | Spezialfelder | -9,20 (178) | -9,39 (178) | +0,185 [-0,602; +0,973] (89) |
   | Vertikale Reihen | 7,86 (122) | 8,15 (122) | -0,287 [-1,424; +0,850] (61) |
   | Aeussere Felder | 10,22 (178) | 10,18 (178) | +0,039 [-0,213; +0,292] (89) |

   Endwertung (Platten) gesamt 8,15 / 7,85 je Brett; Waechter Kriteriensumme = Endwertung 400/400 je Seite.
5. Eigene Punkte: 56,33 (+-1,62) / 58,49 (+-1,59) je Brett.
6. Margin zum Gegner: B-A +2,17 Punkte je Partie (SE 0,92, z 2,34, 40 Bloecke). Achtung Einheit: das `marge`-Feld
   im plate_points-Abschnitt (-4,335 [-7,936; -0,734]) ist A-B als DIFFERENZ zweier Margins = 2 x (A-B), keine
   Marge je Partie (siehe t17-Bericht).

Runden (B-A je Brett, z ueber 40 Bloecke; rounds-Artefakt): Rundensaldo R1 +0,67 (z 5,82), R2 +1,10 (z 3,25),
R3 +0,01 (z 0,03), R4 +1,00 (z 1,96), R5 -0,31 (z -0,59); Margin kumuliert nach R4 +2,78 (z 3,88);
Endwertung -0,30 (z -0,83); Endstand +2,17 (z 2,34). Bilanz Start + Rundensalden + Endwertung = Endstand ok 400/400.

## 7. K8a: Zugdivergenz (t18, Seed 3)

`python -X utf8 -u tools/probes/value_tower_move_divergence.py --model-a models/alphazero_g2-b28s3_leafeu.onnx
--model-b models/alphazero_g2-b87s3_leafeu.onnx --spec models/g2-b28s3.spec.json --threads 14
--out evaluations/artifacts/value_move_divergence_t18_s3.json`, ohne `--nebenlast` (nichts lief daneben).

Grundmenge: 500 Stellungen (100 je Runde) aus 438 Partien; Einheit: Anteil der Stellungen mit anderem Zug
(A/B = g2-b28s3 gegen g2-b87s3, A/A = Rauschboden A gegen sich selbst), SE in Klammern.

| Runde | n | A/B | A/A | mittl. abs. Wurzelwert-Differenz |
|---|---|---|---|---|
| R1 | 100 | 0,300 (0,046) | 0,190 (0,039) | 0,0182 |
| R2 | 100 | 0,270 (0,045) | 0,200 (0,040) | 0,0236 |
| R3 | 100 | 0,230 (0,042) | 0,300 (0,046) | 0,0193 |
| R4 | 100 | 0,250 (0,044) | 0,160 (0,037) | 0,0305 |
| R5 | 100 | 0,000 (0,000) | 0,120 (0,033) | 0,0 |
| gesamt | 500 | 0,210 (0,019) | 0,194 (0,018) | 0,0183 |

Laufzeit: wanduhr_s 562,8, cpu_s 5605,8, threads 14, 1,126 s je Stellung, `gebremst` false.

## 8. Abweichungen und Auffaelligkeiten (Sammelliste)

1. Aktionsraum im Manifest 415 -> 451 (Abschnitt 2); Netz unveraendert 415, nach Herleitung und Freigabe weiter.
2. Anleitung im Commit `be26f1cb` aelter als Fassung 07:40 (nur 2.1/2.2 und 8 verschieden).
3. Log-Warnung "Cache-Umgebung weicht ab" (`MOSAIC_VAL_POOL`) beim Training; Vergleich mit s1/s2 ungeprueft.
4. Keine Abbrueche, kein Resume, keine Nebenlast.

## 9. Artefakte (SHA-256, erste 16 Zeichen)

| Datei | SHA-256 |
|---|---|
| models/alphazero_g2-b25s3_p.pth | 87d493f7b2163677 |
| models/alphazero_g2-b25s3_p_ep2.pth | f3dad5d519d337b6 |
| models/manifest_train_g2-b25s3_p_20261210_013921.json | 4db42923b8b7ca65 |
| models/alphazero_g2-b28s3.pth | ec343eef6c1bd069 |
| models/alphazero_g2-b28s3_leafeu.onnx | 8a0f5eaab5c39bce |
| models/round_margin_blocks_g2-b87s3_r.pth | 6dddac2800815db0 |
| models/alphazero_g2-b87s3.pth | 5ddfbde1eb32152b |
| models/alphazero_g2-b87s3_leafeu.onnx | 527dee951f96deb6 |
| models/g2-b25s3.spec.json = g2-b28s3.spec.json = g2-b87s3.spec.json | 9795128a7ec0c35f |
| evaluations/artifacts/round_block_posttrain_g2-b28s3.json | c51ef8438026ec45 |
| evaluations/artifacts/round_block_posttrain_g2-b87s3_r.json | 34b3ab3b15d6d143 |
| evaluations/artifacts/round_block_posttrain_g2-b87s3.json | 6b50bbbdc2b205e7 |
| evaluations/artifacts/entity_native_margin_parity_g2-b28s3.json | 2a2d1f206da1392f |
| evaluations/artifacts/entity_native_margin_parity_g2-b87s3.json | e40dd287b1e1c9ca |
| evaluations/artifacts/towers_a1_t18_s3_g2-b28s3_vs_g2-b87s3_s20263101_fixed200.json | 8c693f10743676d3 |
| evaluations/artifacts/towers_a1_t18_s3_rounds.json | 6a7d130eecd0ee37 |
| evaluations/artifacts/towers_a1_t18_s3_columns.json | 7101a55a279efeec |
| evaluations/artifacts/towers_a1_t18_s3_plate_points.json | 4e255aae7305aaf2 |
| evaluations/artifacts/value_move_divergence_t18_s3.json | aacc3ad671e30000 |

STOPP. Es rechnet nichts mehr auf dieser Maschine.
