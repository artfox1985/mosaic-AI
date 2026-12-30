# Arbeitsanweisung: Arena zum Zufallsknoten der Bonusplaettchen (zweite Maschine)

Quelle: `evaluations/PREREG_bonus_chip_chance_node.md` par.4b; bei Widerspruch gilt die Prereg. Verbindung: `docs/additional_machine.md` Abschnitt 0, Weg A
(Platzhalter HAUPTMASCHINE). Kein Commit, kein Push, kein Wheel-Bau, `player_profiles.json` nicht anfassen. Bei jeder Abweichung: anhalten, nichts reparieren, melden.
Das Ergebnis wird dort NICHT gedeutet.

## 1. Umfang

Zwei Arenen zu je 400 Partien, nur Prozessor. Netz g4-b20 gegen sich selbst, Seite A mit `chip_chance` 1, Seite B ohne. Auf der Hauptmaschine dauerten vergleichbare Arenen
rund 3.600 bis 4.500 s je 400 Partien mit 14 Threads; was der Zufallsknoten zusaetzlich kostet, ist noch nicht gemessen. Laeuft dort schon eine Arena oder Erzeugung, erst danach starten.

## 2. Vorbereitung (PowerShell, im Klon)

```
git fetch \\HAUPTMASCHINE\mosaic-AI main
git merge --ff-only FETCH_HEAD
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_lambda_sweep.ps1 -Part fetch -FileTable data/remote_chip_chance/transfer.sha256 -Source \\HAUPTMASCHINE\mosaic-AI
```

Fehlt der Ordner `data/remote_chip_chance` im Klon, vorher anlegen. Soll: letzte Zeile `=== 4 Dateien, ... Abweichung 0`. Das Wheel wird NICHT installiert, sondern in einen eigenen Ordner entpackt:

```
python -m zipfile -e data/remote_chip_chance/mosaic_rust-2.0.1-cp314-cp314-win_amd64.whl data/remote_chip_chance/site
```

## 3. Vergleichslauf (Pflicht)

Zehn Partien, dieselben wie auf der Hauptmaschine. `--threads` nach `docs/additional_machine.md` Abschnitt 0a.

```
$env:MOSAIC_ENTITY_NATIVE = "1"; $env:PYTHONPATH = (Resolve-Path data/remote_chip_chance/site).Path
python -X utf8 -u tools/paired_gating.py --model-a models/alphazero_g4-b20s1_leafeu.onnx --model-b models/alphazero_g4-b20s1_leafeu.onnx --name-a g4-b20s1-chip1 --name-b g4-b20s1-env00 --spec-a models/g4-b20_chip1.spec.json --spec-b models/g4-b20s2_leafeu.spec.json --max-pairs 5 --fixed-length --sims 400 --c-puct 1.5 --block-size 5 --h1 0.65 --seed 20261525 --threads 14 --board-calls sequential --log-games --no-promote-winner --out data/remote_chip_chance/chip_arena_check.json
python -X utf8 -c "import json; a,b=[json.load(open('data/remote_chip_chance/chip_arena_'+n+'.json',encoding='utf-8')) for n in ('reference','check')]; f=lambda d: [dict(g, log=[z for z in g['log'] if 'tiling_st' not in z]) for g in d['games']]; print('GRUEN' if f(a)==f(b) and a['per_pair_scores']==b['per_pair_scores'] else 'ROT', len(a['games']), len(b['games']))"
```

Die Zeilen `tiling_st` im Protokoll tragen Zeitangaben und zaehlen darum nicht mit. Soll: `GRUEN 10 10`. **ROT: nicht starten, melden.**

## 4. Start

Ein Terminal, ohne Pipe und ohne Umleitung, beide Zeilen nacheinander:

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_cell_arena.ps1 -Cell chip -Seed 1 -Threads 14 -EngineDir data/remote_chip_chance/site
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_cell_arena.ps1 -Cell chip -Seed 2 -Threads 14 -EngineDir data/remote_chip_chance/site
```

Meldet die Kette `MOSAIC_*-Variablen in der Shell`, ein frisches Terminal nehmen. In den ersten Zeilen pruefen: `Engine:` zeigt auf `data\remote_chip_chance\site`. Nach einer Unterbrechung
denselben Befehl mit `-Resume` starten. Laptop: am Netzteil, Standby und Ruhezustand aus.

## 5. Ruecktransport

Die Hauptmaschine holt selbst ab. Erst die Pruefsummen, dann als LETZTES den Bericht `evaluations\artifacts\report_g4_chip.md`: Vergleichslauf, Threads, Wanduhr je Arena,
Fortsetzungen, Nebenlast, jede Abweichung. Keine Deutung.

```
Get-FileHash evaluations\artifacts\g4_chip_t18*.json | Select-Object Hash, Path | Export-Csv evaluations\artifacts\hashes_g4_chip.csv -NoTypeInformation
```
