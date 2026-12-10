# Arbeitsanweisung: Paket g2-b13 / g2-b14 (+ Zwilling g2-b29) auf der zweiten Maschine

Auftrag der Hauptsitzung vom 2026-12-03 (Nutzer: *"mach das chip/tiling paket fertig fuer den zweitrechner"*). Arme und
Regeln: `evaluations/PREREG_entity_g2_window.md` par.5b (Zeilen g2-b13, g2-b14, Absatz "Paket fuer die zweite
Maschine" und Absatz "g2-b14 auf dem Teilfenster"; seit 2026-12-08 stehen beide Absaetze in
`evaluations/PREREG_entity_g2_input_package.md` par.1). **S1 (g2-b16) ist NICHT Teil dieser Anweisung:** sein Python-Teil
hebt NUM_ACTIONS auf 451 und kommt erst nach den Trainings von b13, b14 und b29 (so aendert jeder Arm gegen g2-b01
genau eine Sache); dafuer folgt eine eigene Anweisung.

Regeln wie `tools/chains/entity_g2_b25_remote.md`: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und
geschrieben wird im lokalen Klon; `player_profiles.json` nie anfassen; kein Commit, kein Push; waehrend Training und
Arenen keine andere Last auf dieser Maschine. Alles im Terminal-Tab, ohne Pipe und ohne Umleitung.

## 1. Stand holen

1. Den Stand der Hauptmaschine ueber das Netzwerk ziehen, kein `git pull` (Nutzer 2026-12-03). Aus der Freigabe in
   den lokalen Klon kopieren (gleiche relativen Pfade; Grundlage: alle Dateien ausser `evaluations/`, die die
   Paket-Commits 93d9c467, 049e44dc, 70837ae5, 9890b0b8, ecb02133, d262b984 und 3ce8ed0b beruehren):
   - Engine: `engine/src/` (ganzer Ordner), `engine/py/neural_net.py`,
     `engine/tests/fixtures/feature_contract_v1.txt`;
   - Wurzel: `train.py`, `export_onnx.py`, `spec_env.py`;
   - Werkzeuge: `tools/select_arena_epoch.py`, `tools/checkpoint_val_eval.py`, `tools/build_window_entity_g2_chipmem.py`,
     `tools/probes/dose_curve_pairs.py`, `tools/probes/entity_infer_parity_bench.py`,
     `tools/probes/entity_native_margin_parity.py`;
   - Ketten und diese Datei: `tools/chains/entity_g2_b13_followup.ps1`, `tools/chains/entity_g2_b14_followup.ps1`,
     `tools/chains/entity_g2_package_remote.md`;
   - Rezepte: `models/entity_g2_b13.recipe.json`, `models/entity_g2_b14.recipe.json`;
   - Tests (optional, zum Gegenpruefen): `tools/tests/test_input_rescale_v1.py`,
     `tools/tests/test_widen_flat_input_weight.py`, `tools/tests/test_train_manifest_flags.py`.
   Meldet ein Schritt einen fehlenden Import, eine unbekannte Option oder eine fehlende Funktion: die genannte Datei
   ebenfalls aus der Freigabe holen und das im Bericht nennen (die Liste ist aus den Commits hergeleitet, der lokale
   Stand der zweiten Maschine ist von hier aus UNGEPRUEFT).
2. **Wheel neu bauen und installieren** (Engine-Aenderungen: Eingangsskalierung b13, Chip-Gedaechtnis b14, S1-Zellwahl
   ruhend hinter dem Tor "Policy-Breite >= 451"), wie `docs/tessa_remote_generation.md` Teil 1 Schritt 4:
   ```
   cd engine
   python -m maturin build --release
   python -m pip install --force-reinstall --no-deps target/wheels/mosaic_rust-1.1.0-cp314-cp314-win_amd64.whl
   cd ..
   ```
   Ein altes Wheel kennt `chip_memory_values_from_json` nicht; g2-b14 bricht dann beim Cache-Bau ab.
3. Fensterlisten fuer b14/b29 erzeugen (liest `data/window_entity_g2.txt`, das hier liegt):
   ```
   python -X utf8 -u tools/build_window_entity_g2_chipmem.py --verify-fields
   ```
   Erwartet: `2600 Dateien im g2-Fenster, 600 ohne Chip-Felder weggelassen, 2000 bleiben`, Feldpruefung ohne Fund,
   `Val-Split nachgerechnet: dieselben 40 Dateien wie g2-b01`. Jeder Abbruch: melden, nicht umgehen.
4. Modelle: `models/alphazero_g2-b01s1.pth` (A1-Netz) und `models/alphazero_g2-b01s1_p_ep2.pth` (Bezugspunkt der
   Auswahlregel fuer b13s1, Brier-beste Epoche) aus der Freigabe holen, falls sie fehlen; beide sind auf der
   Hauptmaschine gebaut. `alphazero_g2-b01s2.pth` und `alphazero_g2-b01s2_p_ep1.pth` liegen hier seit g2-b01s2. Falls
   sie fehlen, ebenfalls aus der Freigabe: `models/g2-b01sN.spec.json` und
   `models/manifest_train_g2-b01s1_p_20261203_110101.json` (Bezugspunkt fuer die Auswahlregel und Diff-Vorlage fuer
   b13). Die Auswahlregel nimmt je Arm das JUENGSTE Manifest `manifest_train_<arm>_p_*.json`; liegen zu g2-b01sN
   mehrere, muss das juengste das des gueltigen Laufs sein.

## 2. g2-b13 (Eingangsskalierung im Netz), je Seed

```
python -X utf8 -u train.py --recipe models/entity_g2_b13.recipe.json --class base --name g2-b13s1_p --seed 1
```

Pruefungen gleich nach dem Start (sonst abbrechen und melden):
1. Log `2600 Dateien als Fenster gesetzt`, `Val-Split aus 200 von 2600 Kandidaten gezogen (40 Val-Dateien)`.
2. Cache-Schluessel wie g2-b01: `Namenspfad: '.cache_6efe3bdace3a.h5' -- Schluessel 6efe3bdace3a bestaetigt.`
   (Weg B aendert keine Merkmale). Ein anderer Schluessel: NICHT neu mergen, melden.
3. Manifest gegen `models/manifest_train_g2-b01s1_p_20261203_110101.json` diffen: in `cli_args` duerfen sich nur
   `name`, `seed`, `recipe` und `input_rescale_v1` unterscheiden, `mosaic_env` gar nicht.

Danach je Seed die Folgekette (Epoche nach der Auswahlregel, A1, Export, Paritaet, Offline-Vergleich gegen g2-b01sN
auf dem Tessa-Val-Satz; keine Arena, b13 ist offline entscheidbar):
```
& .\tools\chains\entity_g2_b13_followup.ps1 -Seed 1
```

## 3. g2-b29 (Zwilling) und g2-b14 (Chip-Gedaechtnis), je Seed

Beide auf dem Teilfenster (2.000 Dateien mit Chip-Feldern), gleiches Rezept bis auf den Knopf
`MOSAIC_CHIP_MEMORY_FEATURES` (Klasse `chipmem`). Reihenfolge je Seed: erst der Zwilling (Monolith aus den
vorhandenen Block-Caches, nur Mergen), dann b14 (Block-Caches mit Chip-Block werden fuer alle 2.000 Dateien neu
gebaut).

```
python -X utf8 -u train.py --recipe models/entity_g2_b14.recipe.json --class twin --name g2-b29s1_p --seed 1
python -X utf8 -u train.py --recipe models/entity_g2_b14.recipe.json --class chipmem --name g2-b14s1_p --seed 1
```

Pruefungen gleich nach dem Start, je Lauf:
1. Log `2000 Dateien als Fenster gesetzt` und `Val-Split aus 200 von 2000 Kandidaten gezogen (40 Val-Dateien)`.
2. Nur b14: Warmstart-Zeile `flat_branch.0.weight: Eingangsbreite 890 -> 920, 30 neue Spalten null-initialisiert
   ab Spalte 888`. Steht dort `ab Spalte 890` oder fehlt die Zeile: abbrechen und melden (die Buchungs-Spalten
   muessen hinten bleiben, `train.widen_flat_input_weight`).
3. Neuer Cache-Schluessel je Arm (verschieden von 6efe3bdace3a und voneinander); Schluessel im Bericht nennen.
4. Manifeste der beiden Arme gegeneinander diffen: `cli_args` nur `name`, `recipe_class` und gleiche `seed`,
   `mosaic_env` nur `MOSAIC_CHIP_MEMORY_FEATURES`.

Wenn beide Trainings eines Seeds durch sind, die Folgekette (Epochenwahl, beide A1, Exporte, Paritaet auf Records mit
Chip-Feldern, Offline-Vergleich b29 gegen b14 auf den 40 g2-Val-Dateien, dann die gespiegelte Arena A = g2-b29sN,
B = g2-b14sN, Seed 20261401 + 10 x Seed, feste 200 Paare mit mitgeschriebenem SPRT (`--fixed-length`), 14 Threads):
```
& .\tools\chains\entity_g2_b14_followup.ps1 -Seed 1
```
## Epochenwahl: Auswahlregel des Arena-Stands

Beide Ketten waehlen die A1-Epoche nicht mehr nach dem Brier-Minimum, sondern nach der Auswahlregel in
`PREREG_entity_g2_window.md` par.5b (`tools/select_arena_epoch.py`): alle Epochen, deren Wert in R3-R5 nicht
signifikant schlechter ist als der Bezugspunkt, darunter die mit der kleinsten `policy_val_loss`.
- b13: Bezugspunkt g2-b01sN (Brier-beste Epoche), Tessa-Val-Satz.
- b14: Bezugspunkt g2-b29sN (Brier-beste Epoche), die 40 g2-Val-Dateien; b29 selbst geht mit seiner Brier-besten
  Epoche.
- Exit 3 ("keine Epoche haelt den Wert"): b13-Kette bricht ab, b14-Kette endet nach b29. Melden, nicht umgehen.
- Exit 4 ("nichts gewonnen"): A1 und Offline laufen, die b14-Arena entfaellt (Kette endet mit Code 4).
- Artefakt je Arm: `evaluations/artifacts/arena_epoch_<arm>.json` (Tabelle je Epoche mit KIs) in den Bericht.

Mit `-SkipArena` laeuft sie ohne Arena (etwa, wenn die Maschine fuer etwas anderes gebraucht wird); die Arena dann
spaeter einzeln nachholen.

## 4. Bericht an die Hauptsitzung (ueber den Nutzer)

- Je Training: `epoch_history` (`policy_val_loss`, `value_val_brier`), gewaehlte Epoche samt
  `arena_epoch_<arm>.json` und Exit-Code der Auswahl, `laufzeit` mit GPU-Name, Cache-Schluessel.
- b13: `round_block_posttrain_g2-b13sN.json`, Paritaet, `b13sN_vs_b01_tessa_eval.json`, `b13sN_vs_b01_pairs_*.json`.
- b14/b29: `round_block_posttrain_g2-b{14,29}sN.json`, beide Paritaeten, `g2-b{14,29}sN_g2val_eval.json`,
  `b14sN_vs_b29_pairs_*.json`, Arena `paired_g2-b29sN_vs_g2-b14sN_s*.json` samt `arena_columns_b14_*` und
  `plate_points_b14_*`.
- Alles bleibt lokal liegen; die Hauptmaschine holt es ueber die Freigabe dieser Maschine.
