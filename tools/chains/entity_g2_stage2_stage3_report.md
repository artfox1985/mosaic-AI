# Stufe 2 (g2-b82 / g2-b83), Stufe 3 (g2-b84 / g2-b85), Arenen t15 / t16: Bericht der Zweitmaschine

Anweisung: `tools/chains/entity_g2_stage2_stage3_remote.md`, zuerst Fassung vom 2026-12-08, 21:26; nach dem Abbruch
des ersten A1 Fassung vom 2026-12-09, 07:46 (Abschnitt 6a: `--base-epochs`, Basis je Lauf = Epoche mit kleinster
`policy_val_loss`, alle vier Staende, t15 und t16 mit beiden Seeds, Lesung gepoolt ueber 80 Bloecke, kein Verdikt).
Stand dieses Berichts: 2026-12-10, alles abgearbeitet. Dazwischen lief g2-b07 (eigener Bericht
`tools/chains/entity_g2_b07_report.md`).

## 1. Git-Stand und Vorbedingungen (Abschnitt 2)

- `git rev-parse HEAD`: `01c7e0b5` (Fast-Forward von `0946d3cb`, nach Ende von t17 und K8a).
- Erster `git merge --ff-only 01c7e0b5` abgebrochen, woertlich:
  `error: The following untracked working tree files would be overwritten by merge:` (elf Dateien
  `models/g2-b72s1.spec.json` bis `models/g2-b87s2.spec.json`) `Please move or remove them before you merge.
  Aborting`. Alle elf waren laut `git hash-object` gegen `01c7e0b5:<pfad>` bytegleich zum Commit; nach
  Nutzer-Freigabe entfernt, Fast-Forward danach ohne Fehler (git legte sie mit gleichem Inhalt wieder an).
- `git merge-base --is-ancestor 01c7e0b5 HEAD; $LASTEXITCODE`: `0`.
- Lokale Aenderungen erhalten: `evaluations/arena_trends.csv`, `models/entity_g2_generation.recipe.json`,
  `tools/checkpoint_val_eval.py`.
- Mit dem Fast-Forward kam `models/manifest_train_g2-b82s1_p_20261208_181353.json` (abgebrochener Lauf der
  Hauptmaschine). Pruefung 3 unten benutzt nur das hier entstandene Manifest.
- Wheel NICHT neu gebaut (bleibt Engine-Commit `f93cfbe`).
- Unittests: `test_towers_value_arms.py` 70 Tests OK, `test_train_manifest_flags.py` 13 Tests OK.

## 2. Dateien aus der Freigabe (Abschnitt 3), SHA256 Quelle gegen Ziel

| Datei | gleich | SHA256 |
| --- | --- | --- |
| `models/alphazero_g2-b81s1_p_ep2.pth` | ja | `1F9A36161F597B2BE5654BB47E5174511F4F70D5598735857DA65F799B865C3E` |
| `models/alphazero_g2-b81s2_p_ep3.pth` | ja | `E5E5D9876F5DF7A6AE49CC0B750C9B10BC2AC90EF6C71A808F197E948F93CB99` |
| `tools/chains/entity_g2_stage3_a1.ps1` | ja | `709571E25ADB69294C5D8AE9AEF5DC07799A367C7261603EE49FE7E62F5B231F` |
| `evaluations/artifacts/b31_vs_b25_tessa_val_eval.json` | ja | `8A5205CC701877FE95C69863F55EDDB7F3D51D5F4DD71007A7B592D3C7DD4D7E` |

`data/.cache_eb9c542319c1.h5` lag lokal und wurde nicht geholt. Alle Dateien, die laut Abschnitt 3 lokal liegen
muessen, waren vorhanden.

## 3. Stufe 2: Training (Abschnitt 4)

GPU: NVIDIA RTX PRO 500 Blackwell Generation Laptop GPU. Nebenlast bei allen vier Laeufen: keine (waehrend
g2-b83s1_p nur Datei-Kopien von der Freigabe, keine Rechenlast). Gestartet mit
`tools/chains/entity_g2_b82_b83_stage2.ps1`, vorher `-DryRun` je Seed (Befehle wie in der Anweisung).

Pruefungen je Lauf:

| Lauf | Start | P1 Schluessel | P2 Cosine-Versatz / Start-LR | P3 `cli_args` |
| --- | --- | --- | --- | --- |
| g2-b82s1_p | 2026-12-08 22:54:10 | `ff513b06368d` bestaetigt | ab Epoche 3, 4.665e-05 | OK (mu 0.0, start 2, epochs 6) |
| g2-b83s1_p | 2026-12-08 23:31:47 | `ff513b06368d` bestaetigt | ab Epoche 3, 4.665e-05 | OK (mu 0.5, start 2, epochs 6) |
| g2-b82s2_p | 2026-12-09 00:07:57 | `ff513b06368d` bestaetigt | ab Epoche 4, 4.268e-05 | OK (mu 0.0, start 3, epochs 5) |
| g2-b83s2_p | 2026-12-09 00:39:19 | `ff513b06368d` bestaetigt | ab Epoche 4, 4.268e-05 | OK (mu 0.5, start 3, epochs 5) |

P3 im Einzelnen, alle vier: `load` und `margin_form_teacher` = `g2-b81s1_p_ep2` (Seed 1) bzw. `g2-b81s2_p_ep3`
(Seed 2), `margin_form_teacher_scope` full, `_source` same, `_output` main, `lr_t_max` 12, `lr` 5e-05.

Warnung im Log jedes Laufs: `Cache-Umgebung weicht ab (MOSAIC_*-Fingerabdruck): MOSAIC_VAL_POOL:
Cache='<nicht gesetzt>' jetzt='^selfplay_g1-b58-policy_'`. Denselben Wert traegt das Manifest von g2-b81s1_p der
Hauptmaschine (`mosaic_env`); der Schluessel wurde bestaetigt, es wurde nichts neu gemergt.

Lehrer-Tabellen: Seed 1 im ersten Lauf gerechnet (Trainingssatz 79 s, `.teacher_form_4b9ea8da8f496c83.pt`, Val
`.teacher_form_a4be2af38cb11606.pt`), Seed 2 ebenso (75 s, `.teacher_form_3120fd9a884bcaed.pt`, Val
`.teacher_form_23c34b6ccaf80a8e.pt`); die mu-0,5-Laeufe haben sie geladen.

Manifeste: `manifest_train_g2-b82s1_p_20261208_225411.json`, `manifest_train_g2-b83s1_p_20261208_233149.json`,
`manifest_train_g2-b82s2_p_20261209_000757.json`, `manifest_train_g2-b83s2_p_20261209_003919.json`.

`laufzeit` (aus den Manifesten; Grundmenge 4.916.099 Trainingszustaende, 16 Threads, cuda):

| Lauf | Epochen | wanduhr_s | cpu_s | Datenaufbau s |
| --- | --- | --- | --- | --- |
| g2-b82s1_p | 6 | 2254,6 | 25260,4 | 32,1 |
| g2-b83s1_p | 6 | 2094,8 | 23572,9 | 31,1 |
| g2-b82s2_p | 5 | 1878,3 | 21270,1 | 31,7 |
| g2-b83s2_p | 5 | 1820,6 | 20596,2 | 31,8 |

`epoch_history` (eigener Val-Split, 40 Dateien, 82.413 Zuege; `_epE` zaehlt die Epochen dieses Laufs):

| Lauf | ep | policy_loss | policy_val_loss | value_loss | value_val_loss | value_val_brier | points_loss | points_val_loss |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| g2-b82s1_p | 1 | 1.25034 | 1.28681 | 4.08525 | 4.10432 | 0.18493 | 0.04542 | 0.05753 |
| | 2 | 1.22513 | 1.28120 | 4.08865 | 4.10754 | 0.18493 | 0.04261 | 0.05937 |
| | 3 | 1.20407 | 1.27627 | 4.09052 | 4.10964 | 0.18548 | 0.04056 | 0.06002 |
| | 4 | 1.18523 | 1.27721 | 4.09248 | 4.11070 | 0.18523 | 0.03894 | 0.06092 |
| | 5 | 1.16828 | 1.27375 | 4.09290 | 4.11162 | 0.18580 | 0.03765 | 0.06158 |
| | 6 | 1.15320 | 1.27341 | 4.09358 | 4.11241 | 0.18579 | 0.03668 | 0.06182 |
| g2-b83s1_p | 1 | 1.25067 | 1.28758 | 4.07736 | 4.16995 | 0.18451 | 0.04547 | 0.05763 |
| | 2 | 1.22615 | 1.28190 | 4.07412 | 4.17223 | 0.18441 | 0.04254 | 0.05966 |
| | 3 | 1.20550 | 1.27702 | 4.07507 | 4.17562 | 0.18506 | 0.04035 | 0.06024 |
| | 4 | 1.18692 | 1.27765 | 4.07352 | 4.17697 | 0.18495 | 0.03861 | 0.06117 |
| | 5 | 1.17016 | 1.27415 | 4.07061 | 4.17753 | 0.18537 | 0.03725 | 0.06167 |
| | 6 | 1.15517 | 1.27428 | 4.06938 | 4.17922 | 0.18515 | 0.03624 | 0.06225 |
| g2-b82s2_p | 1 | 1.22723 | 1.28401 | 4.05327 | 4.07845 | 0.18544 | 0.04252 | 0.05905 |
| | 2 | 1.20534 | 1.27611 | 4.05628 | 4.08063 | 0.18550 | 0.04026 | 0.05925 |
| | 3 | 1.18637 | 1.27436 | 4.05831 | 4.08325 | 0.18560 | 0.03866 | 0.06001 |
| | 4 | 1.16936 | 1.27213 | 4.05925 | 4.08429 | 0.18600 | 0.03741 | 0.06031 |
| | 5 | 1.15442 | 1.27550 | 4.05998 | 4.08489 | 0.18582 | 0.03644 | 0.06160 |
| g2-b83s2_p | 1 | 1.22757 | 1.28472 | 4.04600 | 4.16913 | 0.18531 | 0.04266 | 0.05923 |
| | 2 | 1.20640 | 1.27661 | 4.04327 | 4.17083 | 0.18541 | 0.04035 | 0.05935 |
| | 3 | 1.18788 | 1.27535 | 4.03886 | 4.17412 | 0.18566 | 0.03865 | 0.06023 |
| | 4 | 1.17117 | 1.27279 | 4.04074 | 4.17243 | 0.18604 | 0.03732 | 0.06051 |
| | 5 | 1.15644 | 1.27646 | 4.03884 | 4.17282 | 0.18563 | 0.03630 | 0.06171 |

## 4. Standwahl fuer Stufe 3 (Abschnitt 5)

Auswertung je Lauf mit dem Befehl aus Abschnitt 5 (Lehrer zuerst in `--checkpoints`), Artefakte
`evaluations/artifacts/stage3_val_eval_g2-b8{2,3}s{1,2}.json`, gelaufen 2026-12-09 01:10:08 bis 01:17:12.
Warnung von `checkpoint_val_eval.py`: `MOSAIC_DATA_EXCLUDE` (Cache gesetzt, jetzt nicht gesetzt) und
`MOSAIC_VAL_POOL` (Cache `^selfplay_v35-b16-policy-s400-k12_`, jetzt `^selfplay_g1-b58-policy_`); Schluessel
`eb9c542319c1` bestaetigt, die Lehrer-Kontrolle unten trifft.

R3-R5 = zeilengewichteter Brier ueber Runde 3 bis 5, Grundmenge 178.308 Val-Zeilen des Tessa-Val-Satzes je Stand,
Einheit Brier. Die Werte sind je Pfad direkt aus dem Artefakt nachgerechnet (`checkpoints[i].path`,
`round_brier.all`) und stimmen mit der Spalte R3-R5 von `entity_g2_stage1_pick.py` ueberein.
`policy_val_loss` aus `epoch_history` des Trainings-Manifests.

**Lehrer-Kontrolle (Regel 1):** Seed 1 `g2-b81s1_p_ep2` 0.160870 (erwartet 0.16087, Abweichung +0.000000);
Seed 2 `g2-b81s2_p_ep3` 0.161406 (erwartet 0.16141, Abweichung -0.000004). Beide innerhalb 0.00002.

| Lauf | S | ep1 | ep2 | ep3 | ep4 | ep5 | ep6 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| g2-b82s1_p R3-R5 | 0.161370 | 0.161765 | 0.162251 | 0.162086 | 0.161692 | 0.162113 | 0.162426 |
| zulaessig | | nein | nein | nein | nein | nein | nein |
| policy_val_loss | | 1.28681 | 1.28120 | 1.27627 | 1.27721 | 1.27375 | 1.27341 |
| g2-b83s1_p R3-R5 | 0.161370 | 0.161088 | 0.161530 | 0.161446 | 0.160538 | 0.161124 | 0.161646 |
| zulaessig | | ja | nein | nein | ja | ja | nein |
| policy_val_loss | | 1.28758 | 1.28190 | 1.27702 | 1.27765 | 1.27415 | 1.27428 |
| g2-b82s2_p R3-R5 | 0.161906 | 0.162464 | 0.162514 | 0.162071 | 0.162911 | 0.162949 | |
| zulaessig | | nein | nein | nein | nein | nein | |
| policy_val_loss | | 1.28401 | 1.27611 | 1.27436 | 1.27213 | 1.27550 | |
| g2-b83s2_p R3-R5 | 0.161906 | 0.162259 | 0.162812 | 0.162459 | 0.163034 | 0.163462 | |
| zulaessig | | nein | nein | nein | nein | nein | |
| policy_val_loss | | 1.28472 | 1.27661 | 1.27535 | 1.27279 | 1.27646 | |

Wahl:

| Lauf | Fall | gewaehlt |
| --- | --- | --- |
| g2-b82s1_p | 5: keine Epoche zulaessig | kein A1, keine Arena |
| g2-b83s1_p | 3: kleinste `policy_val_loss` ist ep5 (1.27415), zulaessig | **ep5** |
| g2-b82s2_p | 5: keine Epoche zulaessig | kein A1, keine Arena |
| g2-b83s2_p | 5: keine Epoche zulaessig | kein A1, keine Arena |

Folgen nach der damaligen Regel: t15 waere ganz entfallen, t16 nur mit Seed 1. **Diese Regel ist ueberholt**: die
Fassung vom 2026-12-09, 07:46 ersetzt Zulaessigkeitsschwelle und Fall 5. Die Tabelle oben bleibt als Beleg stehen.

Neue Regel (Abschnitt 6a Punkt 3): Basis je Lauf = Epoche mit kleinster `policy_val_loss` (Spalten oben), alle vier
Staende gehen in Stufe 3.

| Version | Basis | policy_val_loss | `--base-epochs` |
| --- | --- | --- | --- |
| g2-b84s1 | `g2-b82s1_p_ep6` | 1.27341 | 6 |
| g2-b85s1 | `g2-b83s1_p_ep5` | 1.27415 | 6 |
| g2-b84s2 | `g2-b82s2_p_ep4` | 1.27213 | 5 |
| g2-b85s2 | `g2-b83s2_p_ep4` | 1.27279 | 5 |

## 5. Stufe 3: A1, Export, Paritaet (Abschnitt 6 und 6a)

### 5.1 Erster Versuch (alte Kette), abgebrochen

`-DryRun` 2026-12-09 01:18:22 fuer `-Version g2-b85s1 -Seed 1 -Base g2-b83s1_p_ep5`: Vorbedingungen erfuellt.
**Lauf ABGEBROCHEN** (ca. 01:20), Meldung woertlich:

```
ABBRUCH: Rezept und Trainings-Manifest des Checkpoints weichen ab:
   epochs: Rezept 8, Manifest 6
A1 g2-b85s1 fehlgeschlagen (1); Kette haelt an (nicht reparieren, melden)
```

Ursache: `tools/probes/round_block_probe.py:761-799` (`recipe_settings`) verglich `epochs` aus `cli_args` des
Trainings-Manifests mit dem Rezept `entity_g2_b25` (8); die Stufe-2-Laeufe tragen `--epochs 6` bzw. `5`. Geschrieben
wurde nichts. Auf der Zweitmaschine wurde nichts repariert.

### 5.2 Korrektur 6a und die vier A1

Die Hauptsitzung hat `--base-epochs` eingefuehrt. Uebernommen aus der Freigabe in den lokalen Klon (nur kopiert, kein
Git-Schritt), SHA256 Quelle gleich Ziel:

| Datei | SHA256 vorher (Klon) | SHA256 nachher = Quelle |
| --- | --- | --- |
| `tools/probes/round_block_probe.py` | `B95B408B...` | `5BCA0543493184EB33A16FBD1E61F67FB04B2C748D37322FACD0AD3CE54EE7E0` |
| `tools/chains/entity_g2_stage3_a1.ps1` | `709571E2...` | `0056F92BB597FC4EF0F196FF2AF373269AF5FF61AD62952BD107836BBDA8DA69` |

Je Version erst `-DryRun`, dann der Lauf (Terminal, ohne Pipe). Die DryRuns zeigten `--base-epochs 6` (Seed 1) und
`--base-epochs 5` (Seed 2) wie gefordert; das Artefakt traegt `recipe.epochs` 6 bzw. 5. Vor dem ersten Lauf lagen
keine Ausgaben von g2-b84 / g2-b85 vor. Die Spec-Dateien `models/g2-b8{4,5}s{1,2}.spec.json` lagen bereits
(Git-Stand); die Kette kopiert nur, wenn sie fehlt, und hat sie nicht angefasst. Gleichheit mit der g2-b28-Spec
bestaetigt der Arena-DryRun (Abschnitt 6).

Aus `evaluations/artifacts/round_block_posttrain_<Version>.json` (`best_epoch_per_block`, `laufzeit`,
`checks.frozen_parameters_unchanged`) und `entity_native_margin_parity_<Version>.json`:

| Version | Basis | beste Epoche je Block R1/R2/R3/R4 | A1 wanduhr_s (16 Threads, cuda) | Kette wanduhr_s | eingefrorene Parameter unveraendert | Paritaet | groesste Abweichung (`policy`) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| g2-b84s1 | `g2-b82s1_p_ep6` | 4 / 2 / 1 / 1 | 576.8 | 613.7 | ja | BESTANDEN | 6.87e-05 |
| g2-b85s1 | `g2-b83s1_p_ep5` | 4 / 2 / 1 / 1 | 539.1 | 575.6 | ja | BESTANDEN | 4.58e-05 |
| g2-b84s2 | `g2-b82s2_p_ep4` | 4 / 2 / 1 / 1 | 480.4 | 514.3 | ja | BESTANDEN | 5.72e-05 |
| g2-b85s2 | `g2-b83s2_p_ep4` | 4 / 1 / 1 / 1 | 555.7 | 593.1 | ja | BESTANDEN | 4.58e-05 |

Die Wert-Ausgaenge der Paritaet lagen in allen vier Faellen bei hoechstens 4.6e-06. Brier Block minus Hauptausgang
(Pruefhaelfte des Tessa-Val-Satzes, 75 Dateien, gepaart je Zeile, `fruehstopp_je_block`; negativ = Block besser):

| Version | R1 | R2 | R3 | R4 |
| --- | --- | --- | --- | --- |
| g2-b84s1 | -0.00266 | -0.00007 | -0.00066 | +0.00053 |
| g2-b85s1 | -0.00085 | +0.00118 | -0.00004 | +0.00048 |
| g2-b84s2 | -0.00066 | -0.00052 | -0.00143 | -0.00062 |
| g2-b85s2 | -0.00047 | -0.00163 | -0.00122 | -0.00065 |

## 6. Arenen t15 / t16 (Abschnitt 7)

Kette `tools/chains/entity_g2_towers_a1_arena.ps1`: 200 Paare = 400 Partien @400 Sims, c_puct 1.5, Bloecke zu 5
Paaren, Basis-Seed 20263101, native Inferenz, 14 Threads, `--board-calls sequential`, feste Laenge. Je Lauf erst
`-DryRun`; alle vier meldeten "ist ein gemeinsames Netz" fuer beide Seiten und "Specs: ... (gleich)". Reihenfolge
t15 s1, t15 s2, t16 s1, t16 s2, nacheinander, 2026-12-09 22:49 bis 2026-12-10 01:33:17. Keine unvollstaendigen
Partien, Anteil 0:0 jeweils 0.

### 6.1 Auswertung woertlich (`towers_arena_block_summary.py`)

t15 (`python -X utf8 tools/probes/towers_arena_block_summary.py t15 g2-b84`):

```
Seed 1: n = 200 Paare = 40 Bloecke, Margin je Partie B-A -0.89 SE 0.90 z -0.99 | wanduhr_s 2308.9 s_je_partie 5.77
    net Runde 1: 0.68 z 4.14
    net Runde 2: 0.10 z 0.36
    net Runde 3: -0.45 z -1.07
    net Runde 4: 0.29 z 0.59
    net Runde 5: -0.65 z -1.48
    net Runde all: -0.04 z -0.05
    tiling_horizontal Runde all: 0.14 z 0.39
    tiling_vertical Runde all: -0.55 z -1.16
    special_points Runde all: -0.48 z -2.67
    floor_tiles Runde all: 0.01 z 0.02
    g2-b28s1: volle_spalten 1.03 spalten_max_hoehe=5.70 spalten_ge4=2.33 spalten_ge3=3.32 zeilen_voll=0.11 zeilen_fuellung_summe=18.15 spezialfelder_belegt=1.48 punkte=57.51 strafleiste_gesamt=8.94
    g2-b84s1: volle_spalten 0.90 spalten_max_hoehe=5.60 spalten_ge4=2.34 spalten_ge3=3.39 zeilen_voll=0.08 zeilen_fuellung_summe=18.00 spezialfelder_belegt=1.30 punkte=56.62 strafleiste_gesamt=8.95
    Plattenpunkte A-B 0.85 [0.11; 1.60]
Seed 2: n = 200 Paare = 40 Bloecke, Margin je Partie B-A 0.69 SE 0.91 z 0.76 | wanduhr_s 2409.0 s_je_partie 6.02
    net Runde 1: 0.47 z 3.32
    net Runde 2: 0.62 z 1.99
    net Runde 3: -0.13 z -0.35
    net Runde 4: -0.25 z -0.59
    net Runde 5: 0.18 z 0.46
    net Runde all: 0.89 z 1.15
    tiling_horizontal Runde all: -0.11 z -0.31
    tiling_vertical Runde all: -0.95 z -1.93
    special_points Runde all: -0.24 z -1.23
    floor_tiles Runde all: -0.09 z -0.28
    g2-b28s2: volle_spalten 1.06 spalten_max_hoehe=5.72 spalten_ge4=2.37 spalten_ge3=3.30 zeilen_voll=0.14 zeilen_fuellung_summe=18.19 spezialfelder_belegt=1.44 punkte=56.12 strafleiste_gesamt=9.29
    g2-b84s2: volle_spalten 1.01 spalten_max_hoehe=5.71 spalten_ge4=2.27 spalten_ge3=3.29 zeilen_voll=0.09 zeilen_fuellung_summe=17.90 spezialfelder_belegt=1.39 punkte=56.81 strafleiste_gesamt=9.20
    Plattenpunkte A-B 0.21 [-0.49; 0.91]
gepoolt: 80 Bloecke, Margin je Partie B-A -0.10 SE 0.64 z -0.16 -> OFFEN
```

t16 (`python -X utf8 tools/probes/towers_arena_block_summary.py t16 g2-b85`):

```
Seed 1: n = 200 Paare = 40 Bloecke, Margin je Partie B-A -0.07 SE 1.02 z -0.07 | wanduhr_s 2288.1 s_je_partie 5.72
    net Runde 1: 0.48 z 3.55
    net Runde 2: -0.19 z -0.64
    net Runde 3: -0.98 z -2.33
    net Runde 4: -0.62 z -1.23
    net Runde 5: 1.28 z 2.59
    net Runde all: -0.04 z -0.04
    tiling_horizontal Runde all: -0.08 z -0.21
    tiling_vertical Runde all: -0.16 z -0.35
    special_points Runde all: -0.45 z -2.06
    floor_tiles Runde all: 0.02 z 0.04
    g2-b28s1: volle_spalten 1.00 spalten_max_hoehe=5.68 spalten_ge4=2.37 spalten_ge3=3.39 zeilen_voll=0.11 zeilen_fuellung_summe=18.25 spezialfelder_belegt=1.46 punkte=57.41 strafleiste_gesamt=8.98
    g2-b85s1: volle_spalten 1.00 spalten_max_hoehe=5.68 spalten_ge4=2.33 spalten_ge3=3.30 zeilen_voll=0.12 zeilen_fuellung_summe=17.99 spezialfelder_belegt=1.36 punkte=57.34 strafleiste_gesamt=9.00
    Plattenpunkte A-B 0.04 [-0.61; 0.69]
Seed 2: n = 200 Paare = 40 Bloecke, Margin je Partie B-A 0.22 SE 1.17 z 0.19 | wanduhr_s 2313.9 s_je_partie 5.78
    net Runde 1: 0.39 z 2.77
    net Runde 2: 0.42 z 1.60
    net Runde 3: -0.15 z -0.38
    net Runde 4: -0.24 z -0.42
    net Runde 5: 0.09 z 0.18
    net Runde all: 0.52 z 0.55
    tiling_horizontal Runde all: -0.34 z -0.73
    tiling_vertical Runde all: -0.20 z -0.40
    special_points Runde all: -0.53 z -2.72
    floor_tiles Runde all: 0.53 z 1.14
    g2-b28s2: volle_spalten 1.00 spalten_max_hoehe=5.70 spalten_ge4=2.40 spalten_ge3=3.31 zeilen_voll=0.14 zeilen_fuellung_summe=18.32 spezialfelder_belegt=1.48 punkte=55.86 strafleiste_gesamt=8.57
    g2-b85s2: volle_spalten 0.99 spalten_max_hoehe=5.68 spalten_ge4=2.30 spalten_ge3=3.23 zeilen_voll=0.08 zeilen_fuellung_summe=17.89 spezialfelder_belegt=1.28 punkte=56.08 strafleiste_gesamt=9.10
    Plattenpunkte A-B 0.30 [-0.45; 1.05]
gepoolt: 80 Bloecke, Margin je Partie B-A 0.08 SE 0.77 z 0.10 -> OFFEN
```

Lesung nach Abschnitt 7 (z >= 2 GEWINN, z <= -2 VERLUST; Vergleichsmass g2-b30 gegen g2-b28 z +2,25): beide Tags
gepoolt OFFEN, |z| <= 0.16. Ein Verdikt wird hier nicht gefaellt.

### 6.2 Siege, Punkte, Laufzeit je Seed (aus dem Arena-Artefakt)

A = g2-b28sN, B = Kandidat. Punkte = Mittel `scores` je Partie, Strafleiste = Mittel `total_floor` je Partie
(Strafpunkte, positiv gezaehlt). Grundmenge je Zeile 400 Partien.

| Tag | Seed | Siege A | Siege B | Paare A 2:0 / B 2:0 / 1:1 | Punkte A | Punkte B | Strafleiste A | Strafleiste B | wanduhr_s | cpu_s | Threads | s je Partie |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| t15 | 1 | 209 | 191 | 53 / 44 / 103 | 57.51 | 56.62 | 8.94 | 8.95 | 2308.9 | 10626.9 | 14 | 5.77 |
| t15 | 2 | 193 | 207 | 46 / 53 / 101 | 56.12 | 56.81 | 9.29 | 9.20 | 2409.0 | 10970.3 | 14 | 6.02 |
| t16 | 1 | 199 | 201 | 45 / 46 / 109 | 57.41 | 57.34 | 8.98 | 9.00 | 2288.1 | 10536.2 | 14 | 5.72 |
| t16 | 2 | 197 | 203 | 50 / 53 / 97 | 55.86 | 56.08 | 8.57 | 9.10 | 2313.9 | 10598.7 | 14 | 5.78 |

Nebenlast waehrend der Arenen: keine Rechenlast ausser Wartschleifen mit einer Prozessabfrage alle 5 Minuten und
Dateilesen; Laufzeiten daher nicht als GEBREMST markiert.

### 6.3 Plattenpunkte je Kriterium (`towers_a1_<Tag>_<Seed>_plate_points.json`)

Mittel je Brett, Grundmenge = Bretter, auf denen das Kriterium aktiv war (je Kriterium verschieden, 122 bis 178 von
400 Brettern je Seite in t15 s1); "Summe" = Endwertung aller Plattenkriterien je Partie ueber alle 400 Bretter.

| Tag / Seed / Seite | Summe | Diagonale Reihen | Eckplatten | Farbenreiche Reihen | Horizontale Reihen | Mehrfarbige Felder | Spezialfelder | Vertikale Reihen | Aeussere Felder |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| t15 s1 g2-b28s1 | 8.40 | 0.77 | 9.23 | 0.21 | 0.36 | 5.82 | -9.40 | 8.72 | 10.07 |
| t15 s1 g2-b84s1 | 7.55 | 0.42 | 8.86 | 0.23 | 0.21 | 6.03 | -9.57 | 7.06 | 10.03 |
| t15 s2 g2-b28s2 | 7.97 | 0.54 | 9.54 | 0.10 | 0.51 | 5.07 | -9.74 | 8.38 | 10.15 |
| t15 s2 g2-b84s2 | 7.76 | 0.18 | 8.77 | 0.31 | 0.30 | 4.85 | -8.95 | 8.15 | 10.10 |
| t16 s1 g2-b28s1 | 7.84 | 0.42 | 9.15 | 0.26 | 0.39 | 5.54 | -9.39 | 7.75 | 9.99 |
| t16 s1 g2-b85s1 | 7.80 | 0.36 | 8.74 | 0.21 | 0.34 | 5.34 | -9.17 | 8.03 | 10.07 |
| t16 s2 g2-b28s2 | 7.57 | 0.77 | 8.59 | 0.21 | 0.36 | 4.66 | -9.62 | 7.69 | 10.41 |
| t16 s2 g2-b85s2 | 7.27 | 0.42 | 8.93 | 0.15 | 0.24 | 4.75 | -9.49 | 7.34 | 9.99 |

### 6.4 Die sechs Standard-Kennzahlen (CLAUDE.md)

1. Reihenauslastung: `zeilen_voll` und `zeilen_fuellung_summe` je Seite in 6.1; der Kandidat fuellt in allen vier
   Laeufen etwas weniger (zeilen_fuellung_summe 0.15 bis 0.43 niedriger, zeilen_voll 0.03 bis 0.06 niedriger, ausser
   t16 s1 +0.01).
2. Spaltenauslastung: `volle_spalten`, `spalten_max_hoehe`, `spalten_ge4`, `spalten_ge3` in 6.1; Unterschiede
   hoechstens 0.13 volle Spalten (t15 s1).
3. Strafleistenauslastung: Strafleiste je Partie in 6.2 (8.57 bis 9.29), `floor_tiles` je Runde gepaart in 6.1 (|z|
   <= 1.14).
4. Plattenpunkte je Kriterium: 6.3, dazu "Plattenpunkte A-B" mit KI in 6.1 (nur t15 s1 schliesst die 0 aus, 0.85
   [0.11; 1.60]).
5. Eigene Punkte: 6.2 (55.86 bis 57.51 je Partie).
6. Margin zum Gegner: Margin je Partie B-A mit SE und z je Seed und gepoolt in 6.1.

Durchgehend in allen vier Laeufen: `special_points` gepaart negativ fuer den Kandidaten (z -2.67 / -1.23 / -2.06 /
-2.72) und `net Runde 1` positiv (z 4.14 / 3.32 / 3.55 / 2.77). Das ist eine Beobachtung, keine Lesung nach
Abschnitt 7.

## 7. Lokal liegende Ergebnisse

- Stufe 2: `models/alphazero_g2-b82s{1,2}_p_ep*.pth`, `models/alphazero_g2-b83s{1,2}_p_ep*.pth` (samt Endstaenden,
  `_best`, `_brierbest` und ONNX), die vier Manifeste aus Abschnitt 3,
  `evaluations/artifacts/stage3_val_eval_g2-b8{2,3}s{1,2}.json`.
- Stufe 3: `models/alphazero_g2-b8{4,5}s{1,2}.pth`, `models/alphazero_g2-b8{4,5}s{1,2}_leafeu.onnx` (samt
  `.ref.txt`), `evaluations/artifacts/round_block_posttrain_g2-b8{4,5}s{1,2}.json`,
  `evaluations/artifacts/entity_native_margin_parity_g2-b8{4,5}s{1,2}.json`.
- Arenen: `evaluations/artifacts/towers_a1_t1{5,6}_s{1,2}_*.json` (je Lauf Arena-Artefakt mit `--log-games`,
  `_rounds`, `_columns`, `_plate_points`).
- Die Kopien `tools/probes/round_block_probe.py` und `tools/chains/entity_g2_stage3_a1.ps1` (Stand 6a) sowie dieser
  Bericht.
