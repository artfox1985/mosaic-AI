# Arbeitsanweisung: lambda-Sweep g4-b10 bis g4-b13 (zweite Maschine)

Quelle: `evaluations/PREREG_entity_g4_lambda_sweep.md` par.7; bei Widerspruch gilt die Prereg. Verbindung: `docs/additional_machine.md`
Abschnitt 0, Weg A (Platzhalter HAUPTMASCHINE). Kein Commit, kein Push, `player_profiles.json` nicht anfassen. Bei jeder Abweichung:
anhalten, nichts reparieren, melden.

## 1. Umfang

Acht Trainings (vier Zellen zu je 2 Seeds, Grafikkarte) und acht Arenen zu 400 Partien gegen g4-b19 (CPU). Beide Teile laufen
nebeneinander, jede Arena wartet auf ihr Training. Ein Rumpf auf 52.000 Partien dauerte hier am 2026-12-13 rund 47 bis 54 Minuten; die
Stufen danach und die Arenen dieser Bauform sind hier nicht gemessen. Nach jeder fertigen Zelle ist ein Halt ohne Verlust moeglich.

## 2. Vorbereitung

1. **Git-Stand:** `git status --short` lesen; `evaluations/arena_trends.csv` darf lokal geaendert sein und bleibt so. Dann

   ```
   git fetch \\HAUPTMASCHINE\mosaic-AI main
   git merge --ff-only FETCH_HEAD
   ```

2. **Dateien** (rund 5,8 GB zu holen, 5.215 Dateien nach Liste, alle per sha256 geprueft; vorhandene mit anderem Inhalt werden nur gemeldet):

   ```
   powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_lambda_sweep.ps1 -Part fetch -Source \\HAUPTMASCHINE\mosaic-AI
   ```

   Soll: letzte Zeile `Abweichung 0`.
3. **Wheel**, nicht neu bauen:

   ```
   python -c "import json,mosaic_rust as m;print(m.version(), json.loads(m.engine_config_json())['contract_hash'])"
   ```

   Soll: `2.0.0 a1741081e1b02a96`.
4. `python -c "import torch;print(torch.__version__, torch.cuda.is_available())"` muss `True` zeigen; die Version in den Bericht.
5. Keine `MOSAIC_*`-Variablen in der Shell, keine andere Last, Netzbetrieb, Ruhezustand aus.

## 3. Trockenlauf

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_lambda_sweep.ps1 -Part train -DryRun
```

Erwartet: keine Zeile mit `WARNUNG` oder `FEHLER`, achtmal `Cache fehlt: False`.

## 4. Start

Zwei Terminals, aus dem Klon, ohne Pipe, ohne Umleitung:

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_lambda_sweep.ps1 -Part train
```

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_lambda_sweep.ps1 -Part arena -Threads 14
```

Die Thread-Zahl darf an die Maschine angepasst werden (`docs/additional_machine.md` Abschnitt 0a); sie steht dann im Bericht.

**In der ersten Epoche der ersten Zelle pruefen:** der Cache-Schluessel `f7f09a74f516` wird bestaetigt, 9.880.549 Zustaende, und die Vorgabe
`0.15,0.15,0.3,0.3,0.3` erscheint. Belegung des Grafikspeichers melden. Bricht der Lauf mit Speichermangel ab: anhalten, nichts verkleinern.

Status: `logs/g4_b1<n>_s<N>_train.status` und `logs/g4_b1<n>_arena_s<N>.status`. **Nach einem Abbruch** nicht einfach neu starten: die Kette
verweigert vorhandene Zieldateien. Stand melden.

## 5. Ruecktransport

Die Hauptmaschine holt selbst ab. Als LETZTES den Bericht `evaluations\artifacts\report_g4_lambda_sweep.md` schreiben: je Seed Wanduhr von
Training und Arena, gewaehlte Epoche, Paritaet bestanden ja/nein, Threads, Torch-Version, Nebenlast oder Akkubetrieb, jede Abweichung.
Davor die Pruefsummen:

```
Get-FileHash models\*g4-b1[0-3]s*, evaluations\artifacts\*g4*b1[0-3]* | Select-Object Hash, Path | Export-Csv evaluations\artifacts\hashes_g4_lambda_sweep.csv -NoTypeInformation
```
