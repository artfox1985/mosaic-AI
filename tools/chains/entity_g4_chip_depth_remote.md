# Arbeitsanweisung: Zufallsknoten der Bonusplaettchen bei gleicher Suchtiefe (zweite Maschine)

Quelle: `evaluations/PREREG_bonus_chip_chance_node.md` par.5; bei Widerspruch gilt die Prereg. Verbindung: `docs/additional_machine.md` Abschnitt 0, Weg A (Platzhalter
HAUPTMASCHINE). Kein Commit, kein Push, kein Wheel-Bau, `player_profiles.json` nicht anfassen. Bei jeder Abweichung: anhalten, nichts reparieren, melden. Das Ergebnis wird dort NICHT gedeutet.

## 1. Umfang

Nur Prozessor, zwei Teile nacheinander. **Teil 1** misst an einzelnen Stellungen, um wie viel laenger die Suche mit Zufallsknoten rechnen muss, um gleich weit vorauszuschauen, und schreibt daraus die
Einstellung fuer Teil 2. **Teil 2** sind zwei Arenen zu je 400 Partien mit dieser Einstellung.

Dauer, HERLEITUNG aus der Gegenprobe (889 s fuer 5.280 Sucheinheiten mit 14 Prozessen) und den Arenen t182 / t183 (rund 3.200 s je Arena): Teil 1 etwa ein bis zwei Stunden. Teil 2 haengt am gemessenen
Faktor, bei vierfacher Suche etwa 2 bis 2,5 Stunden je Arena. Beide Teile zeigen ihren Fortschritt. Laptop: am Netzteil, Standby und Ruhezustand aus.

## 2. Vorbereitung (PowerShell, im Klon)

Den Ordner `data/remote_chip_depth` im Klon vorher anlegen.

```
git fetch \\HAUPTMASCHINE\mosaic-AI main
git merge --ff-only FETCH_HEAD
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_lambda_sweep.ps1 -Part fetch -FileTable data/remote_chip_depth/transfer.sha256 -Source \\HAUPTMASCHINE\mosaic-AI
```

Soll: letzte Zeile `=== 4 Dateien, ... Abweichung 0`. Es ist ein NEUES Wheel. Es wird nicht installiert, sondern in einen eigenen Ordner entpackt:

```
python -m zipfile -e data/remote_chip_depth/mosaic_rust-2.0.1-cp314-cp314-win_amd64.whl data/remote_chip_depth/site
```

## 3. Vergleichslauf (Pflicht)

Zehn Partien, dieselben wie auf der Hauptmaschine. Frisches Terminal, ohne Pipe und ohne Umleitung.

```
$env:MOSAIC_ENTITY_NATIVE = "1"; $env:PYTHONPATH = (Resolve-Path data/remote_chip_depth/site).Path
python -X utf8 -c "import mosaic_rust; print(mosaic_rust.__file__)"
python -X utf8 -u tools/paired_gating.py --model-a models/alphazero_g4-b20s1_leafeu.onnx --model-b models/alphazero_g4-b20s1_leafeu.onnx --name-a g4-b20s1-chip1 --name-b g4-b20s1-env00 --spec-a models/g4-b20_chip1.spec.json --spec-b models/g4-b20_r5exact0.spec.json --max-pairs 5 --fixed-length --sims 400 --c-puct 1.5 --block-size 5 --h1 0.65 --seed 20261525 --threads 14 --board-calls sequential --log-games --no-promote-winner --out data/remote_chip_depth/check.json
python -X utf8 -c "import json; a,b=[json.load(open(p,encoding='utf-8')) for p in ('data/remote_chip_chance/chip_arena_reference.json','data/remote_chip_depth/check.json')]; f=lambda d: [dict(g, log=[z for z in g['log'] if 'tiling_st' not in z]) for g in d['games']]; print('GRUEN' if f(a)==f(b) and a['per_pair_scores']==b['per_pair_scores'] else 'ROT', len(a['games']), len(b['games']))"
```

Die zweite Zeile muss auf `data\remote_chip_depth\site` zeigen. Soll am Ende: `GRUEN 10 10`. **ROT: nicht starten, melden.**

## 4. Teil 1: Stellungen (dasselbe Terminal)

```
python -X utf8 -u tools/probes/chip_chance_depth_probe.py --workers 14 --out evaluations/artifacts/chip_chance_depth_probe.json --spec-out evaluations/artifacts/chip_depth_specs/g4-b20_chip1_depth.spec.json
```

`--workers` nach `docs/additional_machine.md` Abschnitt 0a. Der Lauf hat keinen Zwischenstand: nach einem Abbruch beginnt er von vorn. Am Ende muessen `KONTROLLE GRUEN` und eine Zeile `Spec: ... Faktoren [...]`
stehen. **`KONTROLLE ROT` oder `KEINE SPEC`: Teil 2 nicht starten, melden.**

## 5. Teil 2: Arenen

Frisches Terminal (sonst meldet die Kette `MOSAIC_*-Variablen in der Shell`), beide Zeilen nacheinander:

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_cell_arena.ps1 -Cell chipdepth -Seed 1 -Threads 14 -EngineDir data/remote_chip_depth/site
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_cell_arena.ps1 -Cell chipdepth -Seed 2 -Threads 14 -EngineDir data/remote_chip_depth/site
```

In den ersten Zeilen pruefen: `Engine:` zeigt auf `data\remote_chip_depth\site`. Nach einer Unterbrechung denselben Befehl mit `-Resume` starten.

## 6. Ruecktransport

Die Hauptmaschine holt selbst ab. Erst die Pruefsummen, dann als LETZTES den Bericht `evaluations\artifacts\report_g4_chip_depth.md`: Vergleichslauf, die Faktoren je Runde, Prozesse, Wanduhr je Teil,
Fortsetzungen, Nebenlast, jede Abweichung; zu den Arenen die sechs Standard-Kennzahlen je Seite. Keine Deutung.

```
Get-FileHash evaluations\artifacts\g4_chipdepth_t19*.json, evaluations\artifacts\chip_chance_depth_probe.json, evaluations\artifacts\chip_depth_specs\*.json | Select-Object Hash, Path | Export-Csv evaluations\artifacts\hashes_g4_chip_depth.csv -NoTypeInformation
```
