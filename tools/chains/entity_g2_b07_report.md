# Bericht zweite Maschine: g2-b07 (Austausch der aeltesten Aera), Training beider Seeds

Auftrag: `tools/chains/entity_g2_b07_remote.md` (Prereg `evaluations/PREREG_entity_g3_window.md` par.11 A).
Ausgefuehrt am 2026-12-09 im lokalen Klon der zweiten Maschine, Klon-Stand `01c7e0b`, Wheel unveraendert `f93cfbe`.
Nur Training, kein A1, kein Export fuer Arenen, keine Arena. Lesung offline auf der Hauptmaschine (gegen g2-b01sN,
gepaart je Zustand, Tessa-Val-Satz); hier wird nichts entschieden.

## 1. Vorbereitung

`tools/build_window_entity_g2_b07.py` und `models/entity_g2_b07.recipe.json` aus der Freigabe kopiert, SHA256 gleich
der Quelle, Git-Blob gleich dem Freigabe-Stand. Ausgabe des Fensterwerkzeugs woertlich:

```
2600 Dateien im g2-Fenster, 400 der aeltesten Aera entfernt, 400 Ersatzdateien value-plain, Fenster 2600
Val-Split nachgerechnet: dieselben 40 Dateien wie g2-b01 (val_frac 0.0154)
```

| Liste | Eintraege | SHA256 |
|---|---|---|
| `data/window_entity_g2_b07.txt` | 2600 | `30804ff4141c92757beaa734016a131296b14d7f092b884782dd427a8f974447` |
| `data/window_entity_g2_b07_train.txt` | 2560 | `87945a61c8a6063472c7375a3423dafbbd9ca373026703118d252f7c20bae1d9` |
| `data/window_entity_g2_b07_val.txt` | 40 | `4a159a95980247763d67b99df230d714cb9ab3f2556ae4ced4aba9b0056f2538` |

Je Liste eine Kommentar-Kopfzeile zusaetzlich. Im Fenster: 400 Dateien `g1-b58-value-plain`, 0 Dateien `v34-b01-value`.

## 2. Pruefungen je Seed

Befehl: `python -X utf8 -u train.py --recipe models/entity_g2_b07.recipe.json --class base --name g2-b07sN_p --seed N`

| Pruefung | g2-b07s1 | g2-b07s2 |
|---|---|---|
| 1 Fenster / Val-Split | 2600 Fensterdateien; "Val-Split aus 200 von 2600 Kandidaten gezogen (40 Val-Dateien)"; geladen 2560 Dateien | gleich |
| 2 Cache-Schluessel | NEU gebaut: `.cache_24e3e75c4b7f.h5` (ungleich `6efe3bdace3a` von g2-b01) | "Schluessel 24e3e75c4b7f bestaetigt", kein Neubau |
| 3 Manifest | `cli_args` gegen g2-b01s2: nur `file_list`, `name`, `seed` verschieden; `mosaic_env` gleich | gegen g2-b07s1: nur `name`, `seed` verschieden; `mosaic_env` gleich |

Cache-Bau (Seed 1), Terminalausgabe woertlich: `Datensatz geladen: 4998958 Züge. (Features pro Zug: 890) – 6968.4s` (Gedankenstrich im Original lang, hier nach Dokumentregel ersetzt);
`datenaufbau_s` im Manifest 7060,7 (inklusive Schreiben des HDF5-Caches). Der Bau laeuft einkernig.

## 3. Verlauf je Epoche (aus `epoch_history`)

Val-Werte auf den 40 Val-Dateien. Train-Verluste: `policy_loss`, `value_loss`, `points_loss`.

g2-b07s1 (`models/manifest_train_g2-b07s1_p_20261209_073113.json`):

| Ep | LR | policy_val_loss | value_val_brier | value_val_loss | points_val_loss | val_combined | policy_loss | value_loss | points_loss |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 5,00e-05 | 1,35000 | 0,18413 | 4,21784 | 0,0548 | 1,4142 | 1,3720 | 4,1525 | 0,0568 |
| 2 | 4,91e-05 | 1,33946 | **0,18208** | 4,21843 | 0,0548 | 1,4032 | 1,3176 | 4,1253 | 0,0532 |
| 3 | 4,67e-05 | **1,33500** | 0,18258 | 4,21753 | 0,0553 | 1,3992 | 1,2736 | 4,1062 | 0,0510 |
| 4 | 4,27e-05 | 1,34128 | 0,18270 | 4,22210 | 0,0561 | 1,4058 | 1,2320 | 4,0902 | 0,0494 |
| 5 | 3,75e-05 | 1,34689 | 0,18237 | 4,22750 | 0,0569 | 1,4118 | 1,1914 | 4,0755 | 0,0481 |
| 6 | 3,15e-05 | 1,36086 | 0,18310 | 4,23560 | 0,0568 | 1,4259 | 1,1501 | 4,0639 | 0,0471 |
| 7 | 2,50e-05 | 1,37583 | 0,18354 | 4,24923 | 0,0573 | 1,4412 | 1,1105 | 4,0546 | 0,0463 |
| 8 | 1,85e-05 | 1,39285 | 0,18396 | 4,25005 | 0,0576 | 1,4584 | 1,0738 | 4,0460 | 0,0457 |

g2-b07s2 (`models/manifest_train_g2-b07s2_p_20261209_102011.json`):

| Ep | LR | policy_val_loss | value_val_brier | value_val_loss | points_val_loss | val_combined | policy_loss | value_loss | points_loss |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 5,00e-05 | 1,34779 | 0,18374 | 4,21897 | 0,0549 | 1,4120 | 1,3719 | 4,1519 | 0,0568 |
| 2 | 4,91e-05 | 1,34067 | 0,18286 | 4,21905 | 0,0547 | 1,4046 | 1,3178 | 4,1253 | 0,0531 |
| 3 | 4,67e-05 | 1,33910 | 0,18231 | 4,21669 | 0,0563 | 1,4037 | 1,2738 | 4,1053 | 0,0510 |
| 4 | 4,27e-05 | **1,33877** | **0,18174** | 4,22385 | 0,0560 | 1,4031 | 1,2323 | 4,0894 | 0,0493 |
| 5 | 3,75e-05 | 1,35301 | 0,18261 | 4,22587 | 0,0567 | 1,4179 | 1,1913 | 4,0758 | 0,0481 |
| 6 | 3,15e-05 | 1,36264 | 0,18354 | 4,24335 | 0,0574 | 1,4280 | 1,1504 | 4,0635 | 0,0471 |
| 7 | 2,50e-05 | 1,37713 | 0,18394 | 4,24988 | 0,0580 | 1,4429 | 1,1108 | 4,0529 | 0,0463 |
| 8 | 1,85e-05 | 1,39773 | 0,18376 | 4,25265 | 0,0581 | 1,4635 | 1,0739 | 4,0452 | 0,0457 |

Brier-Minimum: Seed 1 Epoche 2 (0,18208), Seed 2 Epoche 4 (0,18174). Minimum `policy_val_loss`: Seed 1 Epoche 3,
Seed 2 Epoche 4. train.py speicherte `_best` (min `val_combined`): Seed 1 Epoche 3, Seed 2 Epoche 4.

## 4. Laufzeit

| Seed | wanduhr_s | davon datenaufbau_s | cpu_s | threads | device | Bemerkung |
|---|---|---|---|---|---|---|
| 1 | 10.115,1 | 7.060,7 | 29.850,8 | 16 | cuda | ein Stueck, Cache-Neubau |
| 2 | 3.403,2 | 41,7 | 19.905,4 | 16 | cuda | ZWEI Segmente, `fortgesetzt_ab_epoche` 5, `segment_wanduhr_s` 2.141,9 |

GPU: NVIDIA RTX PRO 500 Blackwell Generation Laptop GPU (`nvidia-smi`; das Manifest traegt keinen GPU-Namen).
Nebenlast: keine (waehrend beider Laeufe nur Lesezugriffe und Wartschleifen). Seed 2 wurde auf Nutzer-Wunsch waehrend
Epoche 5 manuell abgebrochen (Maschine ging schlafen) und mit `--resume` ab dem Zwischenstand Epoche 4 fortgesetzt;
die Schlafpause liegt zwischen den Segmenten. Epochendauer laut train.py rund 5 bis 6 min.
