# Arbeitsanweisung: lambda-Zusatzpunkt g4-b21 (zweite Maschine)

Quelle: `evaluations/PREREG_entity_g4_lambda_sweep.md` par.9; bei Widerspruch gilt die Prereg. Verbindung: `docs/additional_machine.md`
Abschnitt 0, Weg A (Platzhalter HAUPTMASCHINE). Kein Commit, kein Push, `player_profiles.json` nicht anfassen. Bei jeder Abweichung:
anhalten, nichts reparieren, melden. Die Zellen g4-b10 bis g4-b13 sind gelaufen und ausgewertet (par.8); ihre Dateien bleiben liegen.

## 1. Umfang

Zwei Trainings (Zelle g4-b21, 2 Seeds, Grafikkarte) und zwei Arenen zu 400 Partien gegen g4-b19 (CPU). Beide Teile laufen nebeneinander, jede
Arena wartet auf ihr Training. Gemessen an g4-b10 bis g4-b13 auf dieser Maschine: Training 4.848 bis 7.948 s, Arena rund 3.400 s je Seed (10 Threads);
daraus zusammen rund 3,6 bis 5,4 Stunden (HERLEITUNG).

## 2. Vorbereitung

1. **Git-Stand:** `git status --short` lesen; `evaluations/arena_trends.csv` darf lokal geaendert sein und bleibt so. Dann

   ```
   git fetch \\HAUPTMASCHINE\mosaic-AI main
   git merge --ff-only FETCH_HEAD
   ```

2. **Dateien:** alle Eingaben liegen vom Sweep noch dort, der Befehl prueft sie per sha256 (5.215 Dateien) und holt nur, was fehlt:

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

Erwartet: achtmal `schon fertig` (g4-b10 bis g4-b13), dann zweimal g4-b21 mit `Cache fehlt: False`, keine Zeile mit `WARNUNG` oder `FEHLER`.
Erscheint eine der alten Zellen als neuer Lauf: anhalten und melden.

## 4. Start

Zwei Terminals, aus dem Klon, ohne Pipe, ohne Umleitung:

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_lambda_sweep.ps1 -Part train
```

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_lambda_sweep.ps1 -Part arena -Threads 10
```

10 Threads wie im Sweep; eine andere Zahl steht dann im Bericht.

**In der ersten Epoche von g4-b21s1 pruefen:** der Cache-Schluessel `f7f09a74f516` wird bestaetigt, 9.880.549 Zustaende, und die Vorgabe
`0.3,0.3,0.3,0.7,0.7` erscheint. Bricht der Lauf mit Speichermangel ab: anhalten, nichts verkleinern.

Status: `logs/g4_b21_s<N>_train.status` und `logs/g4_b21_arena_s<N>.status`. **Nach einem Abbruch** nicht einfach neu starten: die Kette
verweigert vorhandene Zieldateien. Stand melden.

## 5. Ruecktransport

Die Hauptmaschine holt selbst ab. Erst die Pruefsummen:

```
Get-FileHash models\*g4-b21s*, evaluations\artifacts\*g4*b21* | Select-Object Hash, Path | Export-Csv evaluations\artifacts\hashes_g4_lambda_b21.csv -NoTypeInformation
```

Als LETZTES den Bericht `evaluations\artifacts\report_g4_lambda_b21.md` schreiben: je Seed Wanduhr von Training und Arena, gewaehlte Epoche,
Paritaet bestanden ja/nein, Threads, Torch-Version, Nebenlast oder Akkubetrieb, jede Abweichung.
