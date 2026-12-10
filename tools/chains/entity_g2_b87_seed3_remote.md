# Arbeitsanweisung: dritter Seed fuer g2-b87 (g2-b25s3, g2-b28s3, g2-b87s3, Arena t18) auf der zweiten Maschine

Auftrag des Koordinators vom 2026-12-08 (Nutzer: *"wenn b87 in seed 3 gepoolt traegt wird das die neue form fuer die
rundenbloecke"*, dann *"ja mach das."*). Registriert in `evaluations/PREREG_entity_round_result_heads.md` par.12;
bei Widerspruch gilt die Prereg. Alles hier ist NEU und UNGELAUFEN.

Regeln wie in den frueheren Anweisungen: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und geschrieben
wird im lokalen Klon; `player_profiles.json` nie anfassen; kein Commit, kein Push; Wheel NICHT neu bauen; waehrend
Training und Arena keine andere Last. Alle Laeufe im Terminal-Tab, ohne Pipe, ohne Umleitung, mit Waechter. Bei
jedem Abbruch und jeder Abweichung: anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

Arena t17 (g2-b87 gegen g2-b28) traegt gepoolt (+1,34 Punkte, z 2,39), aber nur ueber Seed 2. Ein dritter Seed
soll das pruefen. Weil g2-b87sN an Rumpf, Lehrer und Spec des Seeds N haengt, braucht Seed 3 die ganze Reihe:
Grundnetz g2-b25s3, Bestandsform g2-b28s3, neue Form g2-b87s3, dann Arena g2-b28s3 gegen g2-b87s3.

## 2. Vorbedingungen

1. Git-Stand: der Klon braucht Commit `be26f1cb` (enthaelt `01c7e0b5`, den Code von g2-b87, und die vier Dateien
   unter Punkt 2). Erst vorspulen, wenn die Kette davor (Stufe 2/3 und g2-b07, siehe Abschnitt 8) FERTIG ist:
   `be26f1cb` aendert `tools/chains/entity_g2_towers_a1_arena.ps1`, das t15 und t16 benutzen, und einer laufenden
   Kette werden ihre Dateien nicht unter ihr getauscht. Dann `git fetch` aus der Freigabe der Hauptmaschine (dasselbe
   Laufwerk wie beim letzten Vorspulen, nur lesen) und gezielt vorspulen, kein `git pull`:

   ```
   git merge --ff-only be26f1cb
   git rev-parse --short HEAD
   ```

   Erwartet `be26f1c`. Bricht das Vorspulen mit `untracked working tree files would be overwritten` ab: fuer jede
   genannte Datei `git hash-object <pfad>` gegen `git rev-parse be26f1cb:<pfad>` vergleichen. Bytegleiche nach
   Nutzer-Freigabe entfernen (wie beim letzten Vorspulen). `tools/chains/entity_g2_stage3_a1.ps1` ist dabei
   erwartet NICHT bytegleich: sie traegt die Korrektur aus `entity_g2_stage2_stage3_remote.md` Abschnitt 6a und
   wird nach Stufe 3 nicht mehr gebraucht; nach Nutzer-Freigabe in `entity_g2_stage3_a1.ps1.korrektur6a`
   umbenennen (nicht loeschen), dann erneut vorspulen. `tools/probes/round_block_probe.py` (ebenfalls aus 6a,
   lokal geaendert) blockiert nicht, `be26f1cb` aendert sie nicht; sie bleibt lokal geaendert stehen.
   Geprueft am 2026-12-09 gegen den Klon dieser Maschine (Stand `01c7e0b5`): erwartete Blocker beim Vorspulen auf
   `be26f1cb` sind genau `models/entity_g2_b07.recipe.json` und `tools/build_window_entity_g2_b07.py` (beide
   bytegleich) sowie `entity_g2_stage3_a1.ps1` (siehe oben). NICHT auf einen spaeteren Commit vorspulen (etwa
   `68a7bac3`): dessen Bereich aendert `evaluations/arena_trends.csv`, die hier lokal geaendert ist und abweicht;
   das Vorspulen scheitert dann, und Zuruecksetzen oder Stashen ist ausgeschlossen. Der dritte Seed braucht aus
   spaeteren Commits nichts. Die drei lokal geaenderten Dateien (`evaluations/arena_trends.csv`,
   `models/entity_g2_generation.recipe.json`, `tools/checkpoint_val_eval.py`) beruehrt der Bereich
   `0946d3cb..be26f1cb` nicht; sie bleiben stehen. Scheitert das Vorspulen: nichts zuruecksetzen, nichts stashen,
   anhalten, melden. Wheel bleibt `f93cfbe4`, NICHT neu bauen. Der Engine-Code im Bereich betrifft nur die
   Blatt-Stichprobe des Self-Plays (`MOSAIC_LEAF_SAMPLE_K`, Default aus); ob Training und A1 mit dem alten Wheel
   laufen, ist trotzdem UNGEPRUEFT: faellt etwas auf, anhalten und melden.
2. Diese vier Dateien sind NACH `01c7e0b5` geaendert und kommen mit `be26f1cb` (nur kopieren, falls das Vorspulen
   nicht ging und der Nutzer das ausdruecklich so will; gleiche relative Pfade):
   - `tools/chains/entity_g2_b28_remote.ps1` (Seed 3, Schalter `-NoOffline`)
   - `tools/chains/entity_g2_b87.ps1` (Seed 3)
   - `tools/chains/entity_g2_towers_a1_arena.ps1` (Seed 3)
   - `tools/probes/towers_arena_block_summary.py` (Schalter `--extra`)
3. Lokal muessen liegen (nichts davon neu bauen; fehlt etwas, melden): `models/alphazero_g1-b58.pth`,
   `models/entity_g2_b25.recipe.json`, `data/window_entity_g2.txt`, `data/window_entity_g2_train.txt`,
   `data/window_entity_g1_k12_val.txt`, die 2.600 Fenster-Dateien, `data/.cache_ff513b06368d.h5` (Trainings-Monolith
   von g2-b25), `data/.cache_fc527bedb0b2.h5` (Val-Cache der A1-Laeufe), `models/g2-b25s1.spec.json`.
4. Es darf noch NICHTS mit `g2-b25s3`, `g2-b28s3` oder `g2-b87s3` im Namen unter `models/` oder
   `evaluations/artifacts/` liegen. Liegt etwas: nicht ueberschreiben, melden.
5. In der Shell duerfen keine `MOSAIC_*`-Variablen gesetzt sein (`Get-ChildItem Env:MOSAIC_*`).

## 3. Grundnetz g2-b25s3

```
python -X utf8 -u train.py --recipe models/entity_g2_b25.recipe.json --class base --name g2-b25s3_p --seed 3
```

Volle 8 Epochen wie Seed 1 und 2 (gemessen dort 2.607,6 und 4.069,8 s Wanduhr). Abbruch: derselbe Befehl mit
`--resume`. Pruefungen gleich nach dem Start, sonst abbrechen und melden:

1. Log `2600 Dateien als Fenster gesetzt` und `Val-Split aus 200 von 2600 Kandidaten gezogen (40 Val-Dateien)`.
2. Log `Namenspfad: '.cache_ff513b06368d.h5' -- Schluessel ff513b06368d bestaetigt.` Ein anderer Schluessel: NICHT
   neu mergen, melden.
3. Nach dem Lauf das neue Manifest `models/manifest_train_g2-b25s3_p_*.json` gegen
   `models/manifest_train_g2-b25s1_p_20261203_163844.json` diffen: in `cli_args` duerfen sich nur `name` und `seed`
   unterscheiden, in `mosaic_env` nichts. Die `epoch_history` (alle 8 Epochen, `policy_val_loss` und
   `value_val_brier`) in den Bericht.

Gebraucht wird `models/alphazero_g2-b25s3_p_ep2.pth`. Epoche 2 ist FESTGELEGT, unabhaengig davon, wo bei Seed 3 die
Minima liegen.

## 4. Bestandsform g2-b28s3

```
Copy-Item models/g2-b25s1.spec.json models/g2-b25s3.spec.json
& .\tools\chains\entity_g2_b28_remote.ps1 -Seed 3 -NoArena -NoOffline
```

Die Kette macht A1 auf Epoche 2, Export mit Blatt `eu` und die native Paritaet; die Spec von g2-b28s3 kopiert sie
aus der von g2-b25s3. `-NoOffline` ueberspringt den Offline-Vergleich gegen g2-b01, das es fuer Seed 3 nicht gibt.
Pruefen: `evaluations/artifacts/entity_native_margin_parity_g2-b28s3.json` traegt `bestanden: true`.

## 5. Neue Form g2-b87s3

```
& .\tools\chains\entity_g2_b87.ps1 -Seed 3 -DryRun
& .\tools\chains\entity_g2_b87.ps1 -Seed 3
```

Stufe 1 und Stufe 2 wie bei Seed 1 und 2 (b = 30, mu 0). Gemessen auf der Hauptmaschine unter Nebenlast: Stufe 1
2.683 s, Stufe 2 rund 3.850 s. Die Lehrer-Tabelle `data/.teacher_form_*.pt` wird fuer g2-b28s3 neu gerechnet. Die
Kette haelt selbst an, wenn die Paritaet nicht besteht; dann KEINE Arena.

## 6. Arena t18 und Zugvergleich

```
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t18 -A g2-b28s3 -B g2-b87s3 -Seed 3
python -X utf8 -u tools/probes/value_tower_move_divergence.py --model-a models/alphazero_g2-b28s3_leafeu.onnx --model-b models/alphazero_g2-b87s3_leafeu.onnx --spec models/g2-b28s3.spec.json --threads 14 --out evaluations/artifacts/value_move_divergence_t18_s3.json
```

Bauform der Arena wie t17: 200 Paare fester Laenge @400, Blockgroesse 5, nativ, 14 Threads, `sequential`; in t17
rund 2.300 s. Abbruch der Arena: derselbe Befehl mit `-Resume`. Der Zugvergleich lief in t17 rund 580 s. `--nebenlast` nur setzen, wenn wirklich etwas daneben rechnet: jeder Text dort
markiert das Artefakt als gebremst (`value_tower_move_divergence.py:570`).

Auswertung (schreibt nichts):

```
python -X utf8 tools/probes/towers_arena_block_summary.py t17 g2-b87 --extra t18:3
```

Dazu muessen die Artefakte `towers_a1_t17_s{1,2}_*` lokal liegen (sie stammen von dieser Maschine). KEIN Verdikt
schreiben: entschieden wird nach par.12 vom Koordinator.

## 7. Bericht

Neue Datei `tools/chains/entity_g2_b87_seed3_report.md`:

- Git-Stand und Wheel, mit denen gerechnet wurde; welche der vier Dateien aus Abschnitt 2 kopiert wurden;
- g2-b25s3: `epoch_history`, Ergebnis des Manifest-Diffs, Laufzeit aus dem Manifest;
- g2-b28s3 und g2-b87s3: gewaehlte Epochen je Block, Brier und Steigung je Runde aus
  `round_block_posttrain_<Arm>s3.json` (Feld `result_check_half.fruehstopp_je_block`), Paritaet, Laufzeiten;
- Arena t18: die vollstaendige Ausgabe des Auswertungsbefehls (Seed 3 allein und gepoolt ueber 120 Bloecke),
  Plattenpunkte je Kriterium aus `towers_a1_t18_s3_plate_points.json`, Laufzeit, Nebenlast;
- Zugvergleich: Anteil A gegen B und A gegen A je Runde und gesamt mit Standardfehler, Betragsdifferenz des
  Wurzelwerts, Laufzeit;
- jede Abweichung von dieser Anweisung.

Zurueck an die Hauptmaschine (nur auf Nutzer-Anweisung, nur lesend geholt): der Bericht, die Artefakte
`towers_a1_t18_s3_*`, `value_move_divergence_t18_s3.json`, `round_block_posttrain_g2-b28s3.json`,
`round_block_posttrain_g2-b87s3*.json`, das Manifest von g2-b25s3, dazu `alphazero_g2-b28s3*` und
`alphazero_g2-b87s3*` samt Specs.

## 8. Danach

Reihenfolge auf dieser Maschine (Nutzer 2026-12-08): erst `tools/chains/entity_g2_stage2_stage3_remote.md`, dann
`tools/chains/entity_g2_b07_remote.md`, dann der Rest von Stufe 3 (`entity_g2_stage2_stage3_remote.md` Abschnitt
6a), DANACH dieser Auftrag (beginnend mit dem Vorspulen aus Abschnitt 2.1).
Nach dem Bericht dieses Auftrags: STOPP. Hinweis: die Kette `entity_g2_b87.ps1` lief auf dieser Maschine noch nie
(Seed 1 und 2 entstanden auf der Hauptmaschine); erst `-DryRun`, dann der Lauf.
