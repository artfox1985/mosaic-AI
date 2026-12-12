# Arbeitsanweisung: Plan-T-Zelle g3-b03 (beide Seeds) auf der zweiten Maschine

Vom Koordinator am 2026-12-12 geschrieben (Nutzer: *"ok, schreib die anweisung fuer b03 drueben"*). **Gestartet wird
erst, wenn der Nutzer den Auftrag freigibt.** Quelle ist `evaluations/PREREG_entity_g3_experiment_plan.md` (par.3
Zellentabelle, par.8, Phase 3); bei Widerspruch gilt die Prereg.

Regeln wie in den frueheren Anweisungen: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und geschrieben
wird im lokalen Klon; `player_profiles.json` nie anfassen; kein Commit. Alle Laeufe im Terminal-Tab, ohne Pipe, ohne
Umleitung, mit Waechter. Bei jedem Abbruch und jeder Abweichung: anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

g3-b03 = Fenster 26.000, Faktor C an (`margin_form_search_mu` 0,3), D aus (Eingang 890, Cache ohne Chip-Gedaechtnis),
E an (`weight_decay` 1e-4, AdamW); Rezeptklasse `b03` in `models/entity_g3_train.recipe.json`. **Beide Seeds laufen
HIER, nacheinander** (Nutzer 2026-12-12: *"ich will nur dass beide seeds auf einer maschine laufen"*); s1 auf der
Hauptmaschine und s2 hier waere die verbotene Aufteilung. Die Kette je Seed ist `tools/chains/entity_g3_plan_t.ps1`
(Rumpf 4 Epochen, A1, Stufe 1, Stufe 2, Export, native Paritaet, Spec-Kopie), dieselbe wie fuer g3-b01 auf der
Hauptmaschine.

## 2. Vorbedingungen

1. **Git-Stand:** der Commit, der diese Anweisung enthaelt (Hash nennt der Nutzer beim Uebergeben). Vorspulen nur
   per `git merge --ff-only <commit>` aus der Freigabe der Hauptmaschine; vorher `git status --short` lesen. Bricht
   das Vorspulen an lokalen Aenderungen ab: nichts zuruecksetzen, nichts stashen, anhalten, melden.
2. **Kein Wheel-Bau noetig:** seit dem Tessa-Stand hat sich in `engine/src` nichts geaendert (geprueft mit
   `git log 61ae7c98^..HEAD -- engine/src engine/Cargo.toml`: leer). Die neuen Trainingsteile (`engine/py/*.py`)
   laedt `train.py` aus dem Quellbaum (`train.py:196`, `sys.path.insert` auf `engine/py`), nicht aus dem Wheel.
3. **Dateien aus der Freigabe kopieren, Pruefsummen vergleichen.** Beide Listen liegen in der Freigabe unter `data/`
   (Format je Zeile: sha256, Bytes, Pfad relativ zum Projektordner):
   - `data/g3_b03_remote_transfer.sha256`, 1.406 Zeilen: der gefuegte Cache `data/.cache_g3_26k_chip0.h5`
     (864.433.432 Byte), die drei Listen `data/window_entity_g3_26k.txt`, `_26k_train.txt`, `_val.txt`, die
     Startnetze `models/alphazero_g2-b87s1.pth` und `models/alphazero_g2-b87s2.pth`, dazu die 1.400 Self-Play-Dateien
     der Hauptmaschine aus dem Fenster 26.000 (s1-policy 550, s1-excursion 350, s1-dice 100, g1-b58-excursion 200,
     g1-b58-policy 200; 1,55 GB). `train.py --file-list` bricht ab, wenn ein Eintrag der Liste im Datenordner fehlt
     (`train.py:2558`), und der Val-Satz wird aus den Pkl-Dateien geladen, nicht aus dem Cache.
   - `data/g3_b03_remote_parity_corpus.sha256`, 400 Zeilen (410 MB): `data/selfplay_v35-b16-policy-s400_*.pkl`,
     der Vorgabe-Korpus der nativen Paritaetspruefung (`tools/probes/entity_infer_parity_bench.py:40`). Nur kopieren,
     was drueben fehlt; liegt eine Datei schon, muss ihre Pruefsumme passen.
   Die 1.000 Dateien `selfplay_g2-b90s2-*` und die 200 Dateien `selfplay_v35-b16-g3-excursion_*` des Fensters liegen
   drueben schon (Herkunft). Pruefen: alle 2.600 Eintraege aus `data/window_entity_g3_26k.txt` existieren unter `data/`.
   Weicht eine Pruefsumme ab oder fehlt etwas: anhalten, melden.
4. `models/g2-b87s1.spec.json` und `models/g2-b87s2.spec.json` liegen im Repo (sha256 beider
   `9795128a7ec0c35f3f532590bc91774d05e7c76c6a119ce2daeed853cbbe27d1`).
5. Es darf noch nichts mit dem Praefix `alphazero_g3-b03`, `round_margin_blocks_g3-b03` oder `g3-b03` unter `models/`
   liegen (die Kette prueft das auch und bricht ab).
6. In der Shell duerfen keine `MOSAIC_*`-Variablen gesetzt sein (`Get-ChildItem Env:MOSAIC_*`; die Kette prueft das).
7. Keine andere GPU-Last; die Kette sperrt sich gegen laufende `train.py`, `round_block_probe`, `export_onnx`.

## 3. Trockenlauf

```
pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b03 -Seed 1 -NoMerge -DryRun
```

Erwartet: keine WARNUNG-Zeile, Cache `data/.cache_g3_26k_chip0.h5`, Chip-Gedaechtnis False. Jede Warnung: melden.

## 4. Lauf

Beide Seeds nacheinander in EINEM Terminal-Tab, der zweite nur, wenn der erste `fertig` meldet:

```
pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b03 -Seed 1 -NoMerge; if ($LASTEXITCODE -eq 0) { pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b03 -Seed 2 -NoMerge }
```

`-NoMerge`: der Cache kommt fertig aus der Freigabe; fehlt er, bricht die Kette ab, statt ihn aus Bloecken zu fuegen
(die Bloecke liegen nur auf der Hauptmaschine). Status: `logs/g3_plan_t_g3-b03s1.status` und `..._g3-b03s2.status`
(`laeuft <Schritt> seit`, `fertig ... wanduhr_s`, `FEHLER <Schritt> <Code>`).

Beim Rumpf pruefen und melden (erste Minuten):
- `--cache-file: 'data/.cache_g3_26k_chip0.h5' -- Schluessel 65c9ed1f53c1 bestaetigt (2500 Dateien, 4815865 Zustaende)`
  (auf der Hauptmaschine bei g3-b01s1 so erschienen). Anderer Schluessel oder Cache-Bau: anhalten, melden.
- die Warnung `Cache-Umgebung weicht ab ... MOSAIC_VAL_POOL` ist erwartet (der Cache ist aus der Trainingsliste ohne
  Val-Dateien gebaut; die Val-Ziehung aendert die Daten des Caches nicht).
- `Margin-Kopf ... gueltige Marge (margin_eff_final) auf 4815865 von 4815865` und die Zeile zu `root_q` (69,5 % bei
  g3-b01s1).
- beim Start die beiden Zeilen `g3 Faktor E: AdamW, Weight Decay 0.0001` (`train.py:3369`) und `g3 Faktor C:
  Form-Ziel aus der Suche, mu 0.3` (`train.py:3639`); b03 hat beide an, b01 nicht. Fehlt eine: anhalten, melden.

## 5. Ruecktransport und Bericht

Nach `fertig` beider Seeds in die Freigabe der zweiten Maschine legen, mit sha256-Liste:
- je Seed N: `models/alphazero_g3-b03sN.pth`, `models/alphazero_g3-b03sN_leafeu.onnx`, `models/g3-b03sN.spec.json`,
  `models/alphazero_g3-b03sN_p_ep2.pth`, `models/alphazero_g3-b03sN_a1.pth`, `models/round_margin_blocks_g3-b03sN_r.pth`,
  die Trainings-Manifeste `models/manifest_train_g3-b03sN_p_*.json`;
- `evaluations/artifacts/round_block_posttrain_g3-b03sN{_a1,_r,}.json`,
  `evaluations/artifacts/entity_native_margin_parity_g3-b03sN.json`;
- die beiden Status-Dateien und das Terminal-Log je Seed.

Bericht: Wanduhr je Schritt und je Seed (aus Status und Manifest), GPU-Modell, Endwerte der Epochen 1-4 (Verluste,
Val), Paritaet bestanden ja/nein. Laufzeiten drueben sind ungemessen fuer die Planung der Hauptmaschine und werden so
markiert.
